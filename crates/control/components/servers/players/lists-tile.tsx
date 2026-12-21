import type { ListEntry, ManagePlayer, PlayerList, PlayerListsView } from "@volt/api";
import { ClipboardList, Loader2, Plus, Search, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { PlayerHead } from "@/components/servers/console/player-head";
import { isTransitional, type RunLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

const LISTS = ["whitelist", "operators", "bans"] as const satisfies readonly PlayerList[];
/** Rows drawn at once; the search reaches the rest. */
const SHOWN = 100;
/** Lists longer than this get a search field. */
const SEARCH_FROM = 8;

interface ListsTileProps {
  lists?: PlayerListsView;
  error?: string;
  label: RunLabel;
  pending: boolean;
  canAdd: boolean;
  canRemove: boolean;
  manage: (change: Omit<ManagePlayer, "id">) => Promise<boolean>;
  onBan: (name: string) => void;
}

/** The whitelist, operators and bans in tabs, each with a field to add a player. */
export function ListsTile(props: ListsTileProps) {
  const { lists, error, label, canAdd, canRemove } = props;
  const t = useTranslations("servers.players");
  const stopped = label === "offline" || label === "failed";
  const unreachable = label === "noMachine" || label === "machineOffline";
  return (
    <BentoTile title={t("lists")} icon={ClipboardList}>
      {unreachable && !lists ? (
        <TileEmpty>{t(label === "noMachine" ? "noMachine" : "machineOffline")}</TileEmpty>
      ) : error ? (
        <p role="alert" className="text-sm text-danger">{error}</p>
      ) : !lists ? (
        <TileEmpty>{t("loading")}</TileEmpty>
      ) : (
        <Tabs defaultValue="whitelist" className="gap-4">
          <TabsList className="h-auto w-full flex-wrap justify-start group-data-[orientation=horizontal]/tabs:h-auto">
            {LISTS.map((list) => (
              <TabsTrigger key={list} value={list} className="h-7 flex-none px-1.5 text-xs @md:flex-1 @md:px-2 @md:text-sm">
                {t(list)}
                <span className="text-xs text-muted-foreground tabular-nums">{lists[list].length}</span>
              </TabsTrigger>
            ))}
          </TabsList>
          {LISTS.map((list) => (
            <TabsContent key={list} value={list} className="grid gap-4">
              {list === "whitelist" && lists.whitelistOn === false && lists.whitelist.length > 0 && (
                <TileEmpty>{t("whitelistOff")}</TileEmpty>
              )}
              {canAdd && <AddPlayer {...props} list={list} />}
              <Entries {...props} list={list} entries={lists[list]} />
            </TabsContent>
          ))}
          {stopped && canRemove && <p className="text-xs text-muted-foreground">{t("addWhenRunning")}</p>}
          {isTransitional(label) && <p className="text-xs text-muted-foreground">{t("busyLists")}</p>}
          {!canAdd && !canRemove && !isTransitional(label) && !unreachable && (
            <p className="text-xs text-muted-foreground">{t("readOnly")}</p>
          )}
        </Tabs>
      )}
    </BentoTile>
  );
}

function AddPlayer({ list, pending, manage, onBan }: ListsTileProps & { list: PlayerList }) {
  const t = useTranslations("servers.players");
  const [name, setName] = useState("");
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (list === "bans") {
      onBan(name.trim());
      setName("");
    } else if (await manage({ action: "add", list, name: name.trim() })) {
      setName("");
    }
  };
  return (
    <form className="grid gap-1.5" onSubmit={(event) => void submit(event)}>
      <div className="flex flex-wrap gap-2">
        <Input
          value={name}
          onChange={(event) => setName(event.target.value)}
          required
          maxLength={16}
          pattern="\.?[A-Za-z0-9_]+"
          title={t("nameRule")}
          aria-describedby={`${list}-name-rule`}
          autoComplete="off"
          spellCheck={false}
          placeholder={t("name")}
          aria-label={t("name")}
          className="min-w-0 flex-1 basis-40"
        />
        <Button type="submit" disabled={pending || !name.trim()}>
          {pending ? <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" /> : <Plus aria-hidden="true" />}
          {t(`add.${list}`)}
        </Button>
      </div>
      <p id={`${list}-name-rule`} className="text-xs text-muted-foreground">{t("nameRule")}</p>
    </form>
  );
}

function Entries({ list, entries, pending, canRemove, manage }: ListsTileProps & { list: PlayerList; entries: ListEntry[] }) {
  const t = useTranslations("servers.players");
  const [query, setQuery] = useState("");
  if (entries.length === 0) return <TileEmpty>{t(`empty.${list}`)}</TileEmpty>;
  const found = entries.filter((entry) => entry.name.toLowerCase().includes(query.trim().toLowerCase()));
  return (
    <>
      {entries.length > SEARCH_FROM && (
        <div className="relative">
          <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search")} aria-label={t("search")} className="pl-9" />
        </div>
      )}
      {found.length === 0 && <TileEmpty>{t("noMatch")}</TileEmpty>}
      <ul className="divide-y">
        {found.slice(0, SHOWN).map((entry, index) => (
          <li key={`${entry.name}-${index}`} className="flex min-h-12 items-center gap-3 py-1.5">
            <PlayerHead name={entry.name} className="size-7 rounded-md text-sm" />
            <div className="min-w-0 flex-1">
              <p className="truncate text-sm font-medium" title={entry.name}>{entry.name}</p>
              <EntryNote list={list} entry={entry} />
            </div>
            {canRemove && (
              <Button
                variant="ghost"
                size="icon"
                className="shrink-0"
                disabled={pending}
                aria-label={t(`remove.${list}`, { name: entry.name })}
                title={t(`remove.${list}`, { name: entry.name })}
                onClick={() => void manage({ action: "remove", list, name: entry.name })}
              >
                <X aria-hidden="true" />
              </Button>
            )}
          </li>
        ))}
      </ul>
      {found.length > SHOWN && <p className="text-xs text-muted-foreground">{t("more", { count: found.length - SHOWN })}</p>}
    </>
  );
}

function EntryNote({ list, entry }: { list: PlayerList; entry: ListEntry }) {
  const t = useTranslations("servers.players");
  const note =
    list === "operators" && entry.level
      ? t("level", { level: entry.level })
      : list === "bans"
        ? [entry.reason, entry.expires && entry.expires !== "forever" ? t("until", { date: entry.expires }) : ""].filter(Boolean).join(" · ")
        : "";
  return note ? <p className="text-xs break-words text-muted-foreground">{note}</p> : null;
}
