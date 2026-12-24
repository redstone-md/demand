import { rebuildLauncher, type FilesView, type LauncherView, type ServerView } from "@volt/api";
import { CircleCheck, ExternalLink, Hourglass, PackageX, RefreshCw, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { CopyButton } from "@/components/app/copy-button";
import { formatBytes, formatMoment } from "@/components/machines/format";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { AddressProblem } from "@/components/servers/launcher/address-problem";
import { RELIC_DOWNLOAD } from "@/components/servers/launcher/relic";
import { useNotify } from "@/components/servers/plugins/toasts";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const LOADERS: Record<string, string> = { fabric: "Fabric", quilt: "Quilt", forge: "Forge", neoforge: "NeoForge" };

interface FilesCardProps {
  server: ServerView;
  view: LauncherView;
  onView: (view: LauncherView) => void;
}

/** The address players enter, and how far the files they need are. */
export function FilesCard({ server, view, onView }: FilesCardProps) {
  const t = useTranslations("launcher");
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const { files } = view;
  const gather = async () => {
    try {
      onView(await rebuildLauncher({ id: server.id }));
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    }
  };
  return (
    <BentoTile title={t("address.title")} className="shrink-0">
      <div className="grid gap-2">
        <div className="flex h-11 min-w-0 items-center gap-1 rounded-xl border bg-background/60 pr-1 pl-4">
          <span className="min-w-0 flex-1 truncate font-mono font-semibold" title={view.address}>
            {view.address}
          </span>
          <CopyButton text={view.address} label={t("address.copy")} copiedLabel={t("people.copied")} failedLabel={t("people.copyFailed")} className="border-0 bg-transparent" />
        </div>
        <p className="text-sm text-muted-foreground">
          {t("address.text")}{" "}
          <a href={RELIC_DOWNLOAD} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-link underline-offset-4 hover:underline">
            {t("address.download")} <ExternalLink className="size-3.5" aria-hidden="true" />
          </a>
        </p>
        <AddressProblem problem={view.problem} />
      </div>
      {files && (
        <div className="grid gap-3 border-t pt-4">
          <div className="flex items-center justify-between gap-2">
            <h3 className="text-sm font-medium">{t("files.title")}</h3>
            <Button size="icon" variant="ghost" className="size-8" disabled={files.state === "gathering"} onClick={() => void gather()} aria-label={t("files.refresh")} title={t("files.refresh")}>
              <RefreshCw />
            </Button>
          </div>
          <Progressing files={files} />
          <Contents files={files} />
        </div>
      )}
    </BentoTile>
  );
}

/** What happens with the files now. */
function Progressing({ files }: { files: FilesView }) {
  const t = useTranslations("launcher.files");
  const locale = useLocale();
  const serverText = useServerText();
  if (files.state === "gathering") {
    const { done, total } = files;
    return (
      <div role="status" className="grid gap-2">
        <p className="flex items-center gap-2 text-sm">
          <CubeSpinner /> {total > 0 ? t("reading", { done, total }) : t("gathering")}
        </p>
        {total > 0 && <Progress value={(done / total) * 100} aria-label={t("reading", { done, total })} />}
      </div>
    );
  }
  if (files.state === "failed") {
    return (
      <div role="alert" className="grid gap-1 rounded-xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm">
        <p className="flex items-center gap-2 font-medium">
          <TriangleAlert className="size-4 shrink-0 text-danger" aria-hidden="true" /> {t("failed")}
        </p>
        {files.error && <p className="break-words">{serverText(files.error)}</p>}
        {files.builtAt ? <p className="text-muted-foreground">{t("old", { date: formatMoment(files.builtAt, locale) })}</p> : null}
      </div>
    );
  }
  const waiting = files.state === "waiting";
  const Icon = waiting ? Hourglass : CircleCheck;
  return (
    <p role="status" className="flex items-center gap-2 text-sm">
      <Icon className={waiting ? "size-4 shrink-0 text-muted-foreground" : "size-4 shrink-0 text-link"} aria-hidden="true" /> {t(waiting ? "waiting" : "ready")}
    </p>
  );
}

function Contents({ files }: { files: FilesView }) {
  const t = useTranslations("launcher.files");
  if (!files.gameVersion) return null;
  const loader = files.loader ? `${LOADERS[files.loader] ?? files.loader} ${files.loaderVersion}` : t("vanilla");
  return (
    <>
      <ul className="flex flex-wrap gap-2 text-sm tabular-nums">
        {[`Minecraft ${files.gameVersion}`, loader, ...(files.mods > 0 ? [t("mods", { count: files.mods })] : []), ...(files.bytes > 0 ? [formatBytes(files.bytes)] : [])].map((fact) => (
          <li key={fact} className="rounded-lg border bg-background/40 px-2.5 py-1">
            {fact}
          </li>
        ))}
      </ul>
      {files.missing.length > 0 && (
        <details className="rounded-xl border border-chart-4/30 bg-chart-4/10 px-4 py-3 text-sm">
          <summary className="flex cursor-pointer items-center gap-2 font-medium">
            <PackageX className="size-4 shrink-0 text-chart-4" aria-hidden="true" /> {t("missing", { count: files.missing.length })}
          </summary>
          <p className="mt-2 text-muted-foreground">{t("missingText")}</p>
          <ul className="mt-2 grid gap-1">
            {files.missing.map(({ name, url }) => (
              <li key={name} className="truncate">
                {url ? (
                  <a href={url} target="_blank" rel="noreferrer" className="text-link underline-offset-4 hover:underline">
                    {name}
                  </a>
                ) : (
                  name
                )}
              </li>
            ))}
          </ul>
        </details>
      )}
    </>
  );
}
