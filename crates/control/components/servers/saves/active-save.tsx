import type { SaveView, ServerView } from "@volt/api";
import { Copy, Dices, PencilLine } from "lucide-react";
import type { ReactNode } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { GameBanner } from "@/components/games/game-art";
import { formatBytes } from "@/components/machines/format";
import { SaveMark } from "@/components/servers/saves/save-mark";
import { Button } from "@/components/ui/button";

interface ActiveSaveProps {
  save: SaveView;
  server: ServerView;
  /** The server runs, so the save changes right now. */
  live: boolean;
  /** It runs or is about to, so its files are not still enough to copy. */
  running: boolean;
  /** Folders and files that make up the save. */
  paths: string[];
  busy: boolean;
  onRename: () => void;
  onDuplicate: () => void;
  onFolders?: () => void;
}

/** The save in play, over the server's artwork. */
export function ActiveSave({ save, server, live, running, paths, busy, onRename, onDuplicate, onFolders }: ActiveSaveProps) {
  const t = useTranslations("saves");
  const common = useTranslations("common");
  const format = useFormatter();
  const facts: [string, ReactNode][] = [
    [t("facts.size"), formatBytes(save.bytes)],
    [t("facts.played"), live ? t("facts.now") : save.playedAt > 0 ? format.relativeTime(new Date(save.playedAt * 1000), new Date()) : "—"],
  ];
  if (save.version) facts.push([t("facts.version"), <span className="font-mono">{save.version}</span>]);
  for (const item of save.variables) facts.push([item.name, item.value || "—"]);
  if (save.seed) {
    facts.push([
      t("facts.seed"),
      <span className="flex min-w-0 items-center justify-end gap-1">
        <span className="truncate font-mono">{save.seed}</span>
        <CopyButton text={save.seed} label={t("facts.copySeed")} copiedLabel={common("copied")} failedLabel={common("copyFailed")} className="-my-2 -mr-2 shrink-0" />
      </span>,
    ]);
  }
  return (
    <section aria-label={t("current")} className="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-primary/40 bg-primary/10 @4xl:min-h-0">
      <GameBanner name={server.eggName} seed={server.eggId} art={server.art} className="flex h-28 shrink-0 items-end @4xl:h-36" imageClassName="object-[50%_35%]">
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-black/80 via-black/30 to-transparent" />
        <div className="flex min-w-0 items-center gap-3 p-4 text-white">
          <SaveMark save={save} server={server} className="size-14 border-white/20 shadow-lg" />
          <div className="min-w-0">
            <p className="flex items-center gap-2 text-xs font-medium text-white/80">
              <span className="relative flex size-2" aria-hidden="true">
                {live && <span className="absolute inline-flex size-full animate-ping rounded-full bg-primary opacity-60 motion-reduce:animate-none" />}
                <span className="relative inline-flex size-2 rounded-full bg-primary" />
              </span>
              {t("current")}
            </p>
            <h2 className="truncate text-lg font-semibold">{save.name || t("facts.unnamed")}</h2>
          </div>
        </div>
      </GameBanner>
      <div className="flex min-h-0 flex-1 flex-col gap-4 p-4">
        <dl className="grid min-h-0 gap-2.5 overflow-y-auto text-sm">
          {facts.map(([label, value]) => (
            <div key={label} className="flex min-w-0 items-baseline justify-between gap-4">
              <dt className="shrink-0 text-muted-foreground">{label}</dt>
              <dd className="min-w-0 truncate text-right font-medium">{value}</dd>
            </div>
          ))}
          {save.bytes === 0 && (
            <div>
              <dd className="flex items-start gap-2 text-muted-foreground">
                <Dices className="mt-0.5 size-4 shrink-0" aria-hidden="true" /> {t("facts.fresh")}
              </dd>
            </div>
          )}
          <div className="grid gap-1">
            <dt className="text-muted-foreground">{t("facts.folders")}</dt>
            <dd className="grid gap-0.5 font-mono text-xs break-all text-muted-foreground">
              {paths.map((path) => (
                <span key={path}>{path}</span>
              ))}
            </dd>
          </div>
        </dl>
        <div className="mt-auto flex flex-wrap gap-2">
          <Button size="sm" variant="outline" className="flex-1" disabled={busy} onClick={onRename}>
            <PencilLine /> {t("actions.rename")}
          </Button>
          <Button size="sm" variant="outline" className="flex-1" disabled={busy || running} onClick={onDuplicate}>
            <Copy /> {t("actions.duplicate")}
          </Button>
          {onFolders && (
            <Button size="sm" variant="ghost" disabled={busy} onClick={onFolders}>
              {t("actions.folders")}
            </Button>
          )}
        </div>
      </div>
    </section>
  );
}
