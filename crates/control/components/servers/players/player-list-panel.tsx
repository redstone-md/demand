import type { ListEntry, ManagePlayer, PlayerList } from "@volt/api";
import { Plus, Search, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { listed } from "@/components/servers/players/listed";
import { PlayerHead } from "@/components/servers/players/player-head";
import { Quiet } from "@/components/servers/players/quiet";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

export const LISTS = ["whitelist", "operators", "bans"] as const satisfies readonly PlayerList[];
/** Rows drawn at once; the search reaches the rest. */
const SHOWN = 100;
/** Lists longer than this get a search field even when nobody can be added. */
const SEARCH_FROM = 8;

export interface ListActions {
  pending: boolean;
  canAdd: boolean;
  canRemove: boolean;
  manage: (change: Omit<ManagePlayer, "id">) => Promise<boolean>;
  onBan: (name: string) => void;
}

/** One list: a field that finds a player in it and adds one who is not there, over the players. */
export function PlayerListPanel({ list, entries, pending, canAdd, canRemove, manage, onBan }: ListActions & { list: PlayerList; entries: ListEntry[] }) {
  const t = useTranslations("servers.players");
  const [query, setQuery] = useState("");
  const name = query.trim();
  const found = entries.filter((entry) => entry.name.toLowerCase().includes(name.toLowerCase()));
  const known = listed(entries, name);

  const add = async (event: FormEvent) => {
    event.preventDefault();
    if (!canAdd || !name || known) return;
    if (list === "bans") {
      onBan(name);
      setQuery("");
    } else if (await manage({ action: "add", list, name })) {
      setQuery("");
    }
  };
  return (
    <>
      {(canAdd || entries.length > SEARCH_FROM) && (
        <form className="flex shrink-0 gap-2" onSubmit={(event) => void add(event)}>
          <div className="relative min-w-0 flex-1">
            <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
            <Input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              maxLength={16}
              pattern={canAdd ? "\\s*\\.?[A-Za-z0-9_]+\\s*" : undefined}
              title={canAdd ? t("nameRule") : undefined}
              autoComplete="off"
              autoCapitalize="off"
              spellCheck={false}
              placeholder={t(canAdd ? "findOrAdd" : "search")}
              aria-label={t(canAdd ? "findOrAdd" : "search")}
              className="pl-9"
            />
          </div>
          {canAdd && (
            <Button type="submit" disabled={pending || !name || known}>
              {pending ? <CubeSpinner /> : <Plus aria-hidden="true" />}
              {t(`add.${list}`)}
            </Button>
          )}
        </form>
      )}
      {entries.length === 0 ? (
        <Quiet>{t(`empty.${list}`)}</Quiet>
      ) : (
        found.length === 0 && <TileEmpty>{t(canAdd ? "noMatchAdd" : "noMatch")}</TileEmpty>
      )}
      <ul className="-mr-2 grid min-h-0 content-start gap-2 overflow-y-auto overscroll-contain pr-2 @lg:grid-cols-2">
        {found.slice(0, SHOWN).map((entry) => (
          <li key={entry.name} data-gaze className="group flex min-h-14 min-w-0 items-center gap-3 rounded-xl border bg-background/40 py-2 pr-1.5 pl-3 transition-colors hover:border-foreground/20">
            <PlayerHead name={entry.name} id={entry.id} size={32} look="hover" />
            <div className="min-w-0 flex-1">
              <p className="truncate text-sm font-medium" title={entry.name}>{entry.name}</p>
              <EntryNote list={list} entry={entry} />
            </div>
            {canRemove && (
              <Button
                variant="ghost"
                size="icon"
                className="shrink-0 text-muted-foreground hover:bg-destructive/15 hover:text-danger"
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
      {entries.some((entry) => entry.records > 1) && <p className="shrink-0 text-xs text-muted-foreground">{t("recordsHint")}</p>}
      {found.length > SHOWN && <p className="text-xs text-muted-foreground">{t("more", { count: found.length - SHOWN })}</p>}
    </>
  );
}

/** `2027-01-20 10:00:00 +0000`, as the game writes the end of a ban. */
const banEnd = (text: string) => new Date(text.replace(/^(\S+) (\S+) ([+-]\d\d)(\d\d)$/, "$1T$2$3:$4"));

function EntryNote({ list, entry }: { list: PlayerList; entry: ListEntry }) {
  const t = useTranslations("servers.players");
  const format = useFormatter();
  const notes: string[] = [];
  if (list === "operators" && entry.level) notes.push(t("level", { level: entry.level }));
  if (list === "bans" && entry.reason) notes.push(entry.reason);
  if (list === "bans" && entry.expires && entry.expires !== "forever") {
    const end = banEnd(entry.expires);
    notes.push(t("until", { date: Number.isNaN(end.getTime()) ? entry.expires : format.dateTime(end, { dateStyle: "medium", timeStyle: "short" }) }));
  }
  if (notes.length === 0 && entry.records < 2) return null;
  return (
    <p className="line-clamp-2 text-xs break-words text-muted-foreground">
      {notes.join(" · ")}
      {entry.records > 1 && (
        <span className="text-warning">
          {notes.length > 0 && " · "}
          {t("records", { count: entry.records })}
        </span>
      )}
    </p>
  );
}
