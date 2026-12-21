import { powerServer, type CrashPanel, type CrashView, type ServerView } from "@volt/api";
import { RotateCcw, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { formatDuration, formatMoment } from "@/components/machines/format";
import { useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { formatMemory } from "@/components/servers/memory";
import { runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

type Translate = ReturnType<typeof useTranslations<"servers.crash">>;

/** Where a reason is fixed; the tab's own capability decides whether the link shows. */
const FIX = {
  outOfMemory: { tab: "settings", needs: "server.settings", label: "settings" },
  eula: { tab: "settings", needs: "server.settings", label: "settings" },
  javaVersion: { tab: "settings", needs: "server.settings", label: "settings" },
  portInUse: { tab: "settings", needs: "server.settings", label: "settings" },
  missingFile: { tab: "files", needs: "server.files", label: "files" },
  addon: { tab: "plugins", needs: "server.files", label: "plugins" },
} as const;

/** Whether the tile has anything to say. */
export const hasCrashNews = (server: ServerView, panel: CrashPanel) =>
  panel.crashes.length > 0 || (panel.agentOutdated && runLabel(server) === "failed");

/** Why the server stopped on its own, what to do about it, and what Demand does; earlier crashes below. */
export function CrashTile({ server, panel }: { server: ServerView; panel: CrashPanel }) {
  const t = useTranslations("servers.crash");
  const failed = runLabel(server) === "failed";
  const [latest, ...earlier] = panel.crashes;
  return (
    <BentoTile title={failed ? t("title") : t("past")} icon={TriangleAlert} className="@4xl:col-span-3">
      {latest && <Crash server={server} crash={latest} advise={failed} />}
      {failed && panel.agentOutdated && <TileEmpty>{t("outdated")}</TileEmpty>}
      {panel.restart && <Restart server={server} restart={panel.restart} />}
      {earlier.length > 0 && (
        <details className="border-t pt-4">
          <summary className="w-fit cursor-pointer text-sm font-medium text-muted-foreground hover:text-foreground">
            {t("earlier", { count: earlier.length })}
          </summary>
          <div className="mt-3 grid gap-4">
            {earlier.map((crash) => (
              <Crash key={crash.at} server={server} crash={crash} advise={false} />
            ))}
          </div>
        </details>
      )}
    </BentoTile>
  );
}

function Crash({ server, crash, advise }: { server: ServerView; crash: CrashView; advise: boolean }) {
  const t = useTranslations("servers.crash");
  const locale = useLocale();
  const fix = crash.cause in FIX ? FIX[crash.cause as keyof typeof FIX] : undefined;
  // The Plugins tab exists only for software that loads them.
  const fixable = fix && server.capabilities.includes(fix.needs) && (fix.tab !== "plugins" || server.content);
  const facts = [
    formatMoment(crash.at / 1000, locale),
    crash.stage !== "run" && t(crash.stage),
    crash.uptimeSeconds > 0 && t("uptime", { time: uptime(crash.uptimeSeconds, locale, t) }),
    crash.exitCode != null && t("exit", { code: String(crash.exitCode) }),
  ].filter(Boolean);
  return (
    <div className="grid min-w-0 gap-2">
      <div className="grid gap-0.5">
        <p className={advise ? "text-base font-semibold" : "text-sm font-medium"}>{headline(crash, t)}</p>
        <p className="text-xs text-muted-foreground">{facts.join(" · ")}</p>
      </div>
      {advise && <p className="max-w-3xl text-sm leading-relaxed">{advice(crash, server, t)}</p>}
      {crash.evidence && (
        <p className="rounded-lg border border-destructive px-3 py-2 font-mono text-xs break-words text-danger">
          {crash.evidence}
        </p>
      )}
      {crash.lines.length > 0 && (
        <details className="min-w-0 text-sm" open={advise && crash.cause === "unknown"}>
          <summary className="w-fit cursor-pointer text-link underline-offset-4 hover:underline">
            {t("log", { count: crash.lines.length })}
          </summary>
          {/* Reversed, so it opens at the last line: that is where the reason is. */}
          <div tabIndex={0} className="mt-2 flex max-h-80 flex-col-reverse overflow-auto rounded-lg border bg-muted/40 p-3">
            <pre className="font-mono text-xs whitespace-pre-wrap break-words">{crash.lines.join("\n")}</pre>
          </div>
        </details>
      )}
      {advise && (
        <div className="flex flex-wrap gap-2 pt-1">
          {fixable && (
            <Button asChild size="sm">
              <Link href={`/servers/${server.id}/${fix.tab}`}>{t(fix.label)}</Link>
            </Button>
          )}
          {server.capabilities.includes("server.console") && (
            <Button asChild size="sm" variant="outline">
              <Link href={`/servers/${server.id}/console`}>{t("console")}</Link>
            </Button>
          )}
        </div>
      )}
    </div>
  );
}

function Restart({ server, restart }: { server: ServerView; restart: NonNullable<CrashPanel["restart"]> }) {
  const t = useTranslations("servers.crash");
  const text = restart.pending ? "restarting" : restart.gaveUp ? "gaveUp" : "restarted";
  if (!restart.pending && !restart.gaveUp && restart.attempt === 0) return null;
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-4">
      <p className="flex min-w-0 items-start gap-2 text-sm">
        <RotateCcw className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        {t(text, { attempt: restart.attempt, max: restart.max })}
      </p>
      {restart.pending && <Watch />}
      {restart.pending && server.capabilities.includes("server.power") && (
        <Form action={powerServer}>
          <input type="hidden" name="id" value={server.id} />
          <input type="hidden" name="action" value="stop" />
          <Button type="submit" size="sm" variant="outline">
            {t("cancel")}
          </Button>
        </Form>
      )}
    </div>
  );
}

/** Reloads the page often while a restart is on its way. */
function Watch() {
  useAutoRefresh(3);
  return null;
}

function headline(crash: CrashView, t: Translate): string {
  if (crash.cause !== "unknown" || crash.stage === "run") return t(`cause.${crash.cause}`);
  return t(crash.stage === "install" ? "cause.unknownInstall" : "cause.unknownStart");
}

function advice(crash: CrashView, server: ServerView, t: Translate): string {
  switch (crash.cause) {
    case "outOfMemory":
      return t("advice.outOfMemory", { memory: formatMemory(server.memoryMb) });
    case "portInUse":
      return t("advice.portInUse", { port: String(server.port) });
    case "javaVersion":
      return crash.java ? t("advice.javaVersionNumber", { java: String(crash.java) }) : t("advice.javaVersion");
    default:
      return t(`advice.${crash.cause}`);
  }
}

function uptime(seconds: number, locale: string, t: Translate): string {
  return seconds < 60 ? t("seconds", { count: seconds }) : formatDuration(seconds, locale);
}
