import { ArrowUpRight, Search, SearchX, X } from "lucide-react";
import { useMessages, useTranslations } from "use-intl";

import { Input } from "@/components/ui/input";

import { AnySetting } from "./controls/any-setting";
import { Tile } from "./controls/tile";
import { isAbsent, type Saved } from "./draft";
import { useEditor } from "./editor-context";
import { KeyRow } from "./other/key-row";
import { otherKeys } from "./other/other-table";
import { FIELDS, messageId, SECTIONS, type SectionId } from "./schema";

/** Finds a setting by its name, its explanation or its key, in any section. */
export function SearchBox({ query, onQuery }: { query: string; onQuery: (query: string) => void }) {
  const t = useTranslations("properties");
  return (
    <div className="relative">
      <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
      <Input
        type="search"
        value={query}
        onChange={(event) => onQuery(event.target.value)}
        onKeyDown={(event) => event.key === "Escape" && onQuery("")}
        placeholder={t("search")}
        aria-label={t("search")}
        className="h-10 rounded-xl bg-card px-9 [&::-webkit-search-cancel-button]:hidden"
      />
      {query && (
        <button
          type="button"
          onClick={() => onQuery("")}
          aria-label={t("clearSearch")}
          className="absolute top-1/2 right-1.5 grid size-7 -translate-y-1/2 place-items-center rounded-lg text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
          <X className="size-4" aria-hidden="true" />
        </button>
      )}
    </div>
  );
}

/** Keys that match every word of the query, by section. */
function useMatches(query: string, saved: Saved, other: readonly string[]) {
  const { properties } = useMessages();
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const search = (fits: (...texts: string[]) => boolean) => {
  const found = new Map<SectionId, string[]>();
  for (const field of FIELDS.values()) {
    const { label, hint } = properties.fields[messageId(field.key)];
    if (isAbsent(field, saved) || !fits(field.key, label, hint)) continue;
    found.set(field.section, [...(found.get(field.section) ?? []), field.key]);
  }
  const rest = other.filter((key) => fits(key));
  if (rest.length > 0) found.set("other", rest);
  return found;
  };
  const texts = (...parts: string[]) => parts.join(" ").toLowerCase();
  // "port" means a port, not the use-native-transport key; parts of words count only when nothing starts so.
  const starts = search((...parts) => {
    const text = texts(...parts).split(/[^\p{L}\p{N}]+/u);
    return words.every((word) => text.some((part) => part.startsWith(word)));
  });
  return starts.size > 0 ? starts : search((...parts) => words.every((word) => texts(...parts).includes(word)));
}

/** The settings found, to change right here. The message is edited only in its own preview. */
export function SearchResults({ query, onOpen }: { query: string; onOpen: (section: SectionId) => void }) {
  const t = useTranslations("properties");
  const { saved, draft } = useEditor();
  const found = useMatches(query, saved, otherKeys(saved, draft));
  if (found.size === 0) {
    return (
      <div className="grid flex-1 place-content-center justify-items-center gap-3 rounded-2xl border bg-card p-8 text-center text-sm text-muted-foreground" role="status">
        <SearchX className="size-8" aria-hidden="true" />
        {t("noResults", { query: query.trim() })}
      </div>
    );
  }
  return (
    <div className="grid content-start gap-3.5" role="region" aria-label={t("results")}>
      {SECTIONS.filter(({ id }) => found.has(id)).map(({ id }) => {
        const keys = found.get(id) ?? [];
        return (
          <Tile
            key={id}
            title={t(`sections.${id}`)}
            aside={
              <button type="button" onClick={() => onOpen(id)} className="flex items-center gap-1 rounded text-xs text-link underline-offset-4 outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50">
                {t("openSection")} <ArrowUpRight className="size-3.5" aria-hidden="true" />
              </button>
            }
          >
            {id === "other" ? (
              <ul className="divide-y">{keys.map((key) => <KeyRow key={key} name={key} />)}</ul>
            ) : (
              <div className="grid gap-x-6 gap-y-3.5 @2xl:grid-cols-2 [&>fieldset]:col-span-full">
                {keys.map((key) =>
                  FIELDS.get(key)?.kind === "motd" ? (
                    <button key={key} type="button" onClick={() => onOpen(id)} className="rounded-xl border bg-background/40 p-3 text-left text-sm font-medium outline-none hover:border-foreground/20 focus-visible:ring-[3px] focus-visible:ring-ring/50">
                      {t("fields.motd.label")}
                      <span className="block text-xs font-normal text-muted-foreground">{t("fields.motd.hint")}</span>
                    </button>
                  ) : (
                    <AnySetting key={key} name={key} />
                  ),
                )}
              </div>
            )}
          </Tile>
        );
      })}
    </div>
  );
}
