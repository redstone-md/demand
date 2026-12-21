import { powerServer, type CrashPanel, type CrashView, type ServerView } from "@volt/api";
import { RotateCcw, ScrollText } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { CrashDialog } from "@/components/servers/overview/crash-dialog";
import { useCrashText } from "@/components/servers/overview/use-crash-text";
import { runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

/** Where a reason is fixed; the tab's own capability decides whether the link shows. */
const FIX = {
  outOfMemory: { tab: "settings#resources", needs: "server.settings", label: "settings" },
  eula: { tab: "settings#general", needs: "server.settings", label: "settings" },
  javaVersion: { tab: "settings#general", needs: "server.settings", label: "settings" },
  portInUse: { tab: "settings#placement", needs: "server.settings", label: "settings" },
  missingFile: { tab: "files", needs: "server.files", label: "files" },
  addon: { tab: "plugins", needs: "server.files", label: "plugins" },
} as const;

/** What the notice is about: a crash that keeps the server down, a restart after one, or nothing. */
export function crashNews(server: ServerView, panel: CrashPanel): "failed" | "restarted" | null {
  const label = runLabel(server);
  if (label === "failed" && panel.current) return "failed";
  const restarted = panel.restart && panel.restart.attempt > 0 && !panel.restart.pending;
  return restarted && (label === "online" || label === "starting") ? "restarted" : null;
}

interface CrashNoticeProps {
  server: ServerView;
  panel: CrashPanel;
}

/** Why the server stopped on its own, what Demand does about it, and one thing to do. */
export function CrashNotice({ server, panel }: CrashNoticeProps) {
  const t = useTranslations("servers.crash");
  const text = useCrashText(server);
  const [crash] = panel.crashes;
  const { restart } = panel;
  const next = restart && restartKey(restart);
  return (
    <>
      <div className="grid min-w-0 flex-1 basis-72 gap-1">
        <p className="flex flex-wrap items-baseline gap-x-2.5">
          <span className="font-semibold">{text.headline(crash)}</span>
          <span className="text-xs text-muted-foreground">{text.facts(crash)}</span>
        </p>
        <p className="leading-relaxed">{text.advice(crash)}</p>
        {crash.evidence && (
          <p className="line-clamp-2 font-mono text-xs break-words text-danger" title={crash.evidence}>
            {crash.evidence}
          </p>
        )}
        {restart && next && (
          <p className="flex items-start gap-2 text-muted-foreground">
            <RotateCcw className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
            {t(next, { attempt: restart.attempt, max: restart.max })}
          </p>
        )}
      </div>
      <div className="flex flex-wrap gap-2 @max-xl:w-full">
        <Details server={server} panel={panel} />
        {restart?.pending ? <Pending server={server} /> : <Fix server={server} crash={crash} />}
      </div>
    </>
  );
}

/** One line while the server runs again after Demand restarted it. */
export function RestartedNotice({ server, panel }: CrashNoticeProps) {
  const t = useTranslations("servers.crash");
  const { restart, crashes } = panel;
  if (!restart) return null;
  return (
    <>
      <p className="min-w-0 flex-1 basis-60">{t("restarted", { attempt: restart.attempt, max: restart.max })}</p>
      {crashes.length > 0 && <Details server={server} panel={panel} />}
    </>
  );
}

function restartKey(restart: NonNullable<CrashPanel["restart"]>) {
  if (restart.pending) return "restarting";
  if (restart.gaveUp) return "gaveUp";
  return restart.noRoom ? "noRoom" : null;
}

function Details({ server, panel }: CrashNoticeProps) {
  const t = useTranslations("servers.crash");
  return (
    <CrashDialog server={server} crashes={panel.crashes}>
      <Button size="sm" variant="outline">
        <ScrollText /> {t("details")}
      </Button>
    </CrashDialog>
  );
}

function Fix({ server, crash }: { server: ServerView; crash: CrashView }) {
  const t = useTranslations("servers.crash");
  const fix = crash.cause in FIX ? FIX[crash.cause as keyof typeof FIX] : undefined;
  // The Plugins tab exists only for software that loads them.
  if (!fix || !server.capabilities.includes(fix.needs) || (fix.tab === "plugins" && !server.content)) return null;
  return (
    <Button asChild size="sm">
      <Link href={`/servers/${server.id}/${fix.tab}`}>{t(fix.label)}</Link>
    </Button>
  );
}

/** Calls off the restart on its way; the page reloads often until it is made. */
function Pending({ server }: { server: ServerView }) {
  const t = useTranslations("servers.crash");
  useAutoRefresh(3);
  if (!server.capabilities.includes("server.power")) return null;
  return (
    <Form action={powerServer}>
      <input type="hidden" name="id" value={server.id} />
      <input type="hidden" name="action" value="stop" />
      <Button type="submit" size="sm" variant="outline">
        {t("cancel")}
      </Button>
    </Form>
  );
}
