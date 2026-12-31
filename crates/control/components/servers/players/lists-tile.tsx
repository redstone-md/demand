import type { PlayerListsView } from "@volt/api";
import { ClipboardList } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { LISTS, PlayerListPanel, type ListActions } from "@/components/servers/players/player-list-panel";
import { Quiet } from "@/components/servers/players/quiet";
import { isTransitional, type RunLabel } from "@/components/servers/run-badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

interface ListsTileProps extends ListActions {
  lists?: PlayerListsView;
  error?: string;
  label: RunLabel;
}

/** The whitelist, operators and bans in tabs, each with a field to find or add a player. */
export function ListsTile({ lists, error, label, ...actions }: ListsTileProps) {
  const { canAdd, canRemove } = actions;
  const t = useTranslations("servers.players");
  const stopped = label === "offline" || label === "failed";
  const unreachable = label === "noMachine" || label === "machineOffline";
  const note = isTransitional(label)
    ? t("busyLists")
    : stopped && canRemove
      ? t("addWhenRunning")
      : !canAdd && !canRemove && !unreachable
        ? t("readOnly")
        : undefined;
  return (
    <BentoTile title={t("lists")} icon={ClipboardList} className="@4xl:min-h-0">
      {unreachable && !lists ? (
        <Quiet>{t(label === "noMachine" ? "noMachine" : "machineOffline")}</Quiet>
      ) : error ? (
        <p role="alert" className="text-sm text-danger">{error}</p>
      ) : !lists ? (
        <div aria-busy="true" aria-label={t("loading")} className="grid gap-2.5">
          <Skeleton className="h-9" />
          {[0, 1, 2, 3].map((row) => (
            <Skeleton key={row} className="h-14 rounded-xl" />
          ))}
        </div>
      ) : (
        <Tabs defaultValue="whitelist" className="min-h-0 flex-1 gap-3.5">
          <TabsList className="h-auto w-full flex-wrap justify-start group-data-[orientation=horizontal]/tabs:h-auto">
            {LISTS.map((list) => (
              <TabsTrigger key={list} value={list} className="h-7 flex-none px-1.5 text-xs @md:flex-1 @md:px-2 @md:text-sm">
                {t(list)}
                <span className="text-xs text-muted-foreground tabular-nums">{lists[list].length}</span>
              </TabsTrigger>
            ))}
          </TabsList>
          {LISTS.map((list) => (
            <TabsContent key={list} value={list} className="flex min-h-0 flex-col gap-3.5">
              {list === "whitelist" && lists.whitelistOn === false && lists.whitelist.length > 0 && (
                <p className="rounded-lg bg-warning/10 px-3 py-2 text-xs leading-relaxed text-warning">{t("whitelistOff")}</p>
              )}
              <PlayerListPanel {...actions} list={list} entries={lists[list]} />
            </TabsContent>
          ))}
          {note && <p className="shrink-0 text-xs text-muted-foreground">{note}</p>}
        </Tabs>
      )}
    </BentoTile>
  );
}
