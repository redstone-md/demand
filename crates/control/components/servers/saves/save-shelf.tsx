import type { SaveList, SaveView, ServerView } from "@volt/api";
import { Sprout } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActiveSave } from "@/components/servers/saves/active-save";
import { SaveCard, type SaveAction } from "@/components/servers/saves/save-card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Skeleton } from "@/components/ui/skeleton";

const GRID = "grid min-h-0 flex-1 gap-3.5 @4xl:grid-cols-[21rem_minmax(0,1fr)]";

interface SaveShelfProps {
  server: ServerView;
  /** Absent until the machine has answered. */
  list?: SaveList;
  live: boolean;
  running: boolean;
  busy: boolean;
  onAction: (action: SaveAction, save: SaveView) => void;
  onFolders?: () => void;
}

/** The save in play beside the stored ones. */
export function SaveShelf({ server, list, live, running, busy, onAction, onFolders }: SaveShelfProps) {
  const t = useTranslations("saves");
  if (!list) {
    return (
      <div className={GRID} role="status" aria-label={t("loading")}>
        <Skeleton className="h-72 rounded-2xl @4xl:h-full" />
        <div className="rounded-2xl border bg-card p-4">
          <div className="grid gap-3 @2xl:grid-cols-2">
            {[0, 1, 2, 3].map((card) => (
              <Skeleton key={card} className="h-28 rounded-xl" />
            ))}
          </div>
        </div>
      </div>
    );
  }
  const [active, ...stored] = list.saves;
  return (
    <div className={GRID}>
      {active && (
        <ActiveSave
          save={active}
          server={server}
          live={live}
          running={running}
          paths={list.rules.paths}
          busy={busy}
          onRename={() => onAction("rename", active)}
          onDuplicate={() => onAction("duplicate", active)}
          onFolders={onFolders}
        />
      )}
      <section aria-label={t("stored")} className="flex min-h-0 min-w-0 flex-col rounded-2xl border bg-card">
        <header className="flex shrink-0 flex-wrap items-baseline justify-between gap-x-3 px-4 pt-4 pb-3">
          <h2 className="font-semibold">{t("stored")}</h2>
          <p className="text-sm text-muted-foreground">{t("count", { count: stored.length })}</p>
        </header>
        {stored.length === 0 ? (
          <Empty className="pb-10">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <Sprout />
              </EmptyMedia>
              <EmptyTitle>{t("empty.title")}</EmptyTitle>
              <EmptyDescription>{list.rules.fresh ? t("empty.text") : t("empty.noFresh")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          <div className="@container min-h-0 flex-1 px-4 pb-4 @4xl:overflow-y-auto">
            <div className="grid gap-3 @2xl:grid-cols-2 @5xl:grid-cols-3">
              {stored.map((save) => (
                <SaveCard key={save.id} save={save} server={server} busy={busy} onAction={onAction} />
              ))}
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
