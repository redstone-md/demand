import { History, TerminalSquare } from "lucide-react";
import { useTranslations } from "use-intl";

import { PlayerHead } from "@/components/servers/players/player-head";
import { cn } from "@/lib/utils";

import type { Suggestion } from "./suggestions";

interface SuggestionListProps {
  id: string;
  items: Suggestion[];
  active: number;
  onPick: (item: Suggestion) => void;
}

/** The dropdown above the command field; the first item sits nearest the field. */
export function SuggestionList({ id, items, active, onPick }: SuggestionListProps) {
  const t = useTranslations("servers.console");
  return (
    <ul
      id={id}
      role="listbox"
      aria-label={t("suggestions")}
      className="absolute right-2 bottom-full left-2 z-20 mb-1 flex max-h-64 flex-col-reverse overflow-y-auto rounded-lg border border-console-foreground/10 bg-popover p-1 shadow-lg"
    >
      {items.map((item, index) => (
        <li
          key={`${item.kind}:${item.value}`}
          id={`${id}-${index}`}
          role="option"
          aria-selected={index === active}
          // Keeps the focus in the field, so picking does not close the list through blur first.
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => onPick(item)}
          className={cn(
            "flex cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 font-mono text-[12.5px] text-popover-foreground",
            index === active ? "bg-accent text-accent-foreground" : "hover:bg-accent/60",
          )}
        >
          {item.kind === "player" ? (
            <PlayerHead name={item.label} />
          ) : item.kind === "history" ? (
            <History className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
          ) : (
            <TerminalSquare className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
          )}
          <span className="min-w-0 flex-1 truncate">{item.label}</span>
          <span className="font-sans text-[10px] text-muted-foreground uppercase">{t(`source.${item.kind}`)}</span>
        </li>
      ))}
    </ul>
  );
}
