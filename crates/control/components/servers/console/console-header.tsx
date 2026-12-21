import { Download, Search, TerminalSquare } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

import type { LevelFilter } from "./format";

const LEVELS: LevelFilter[] = ["all", "warnings", "errors"];

interface ConsoleHeaderProps {
  count: number;
  query: string;
  onQuery: (query: string) => void;
  level: LevelFilter;
  onLevel: (level: LevelFilter) => void;
  reconnecting: boolean;
  /** `null` disables the button: there is nothing to save. */
  onDownload: (() => void) | null;
}

/** The bar above the lines: title and count, the filter, level chips and the download button. Layout after
 * 21st.dev's Log Viewer (klyv-ui): search first, chips beside it, a line count. */
export function ConsoleHeader(props: ConsoleHeaderProps) {
  const { count, query, onQuery, level, onLevel, reconnecting, onDownload } = props;
  const t = useTranslations("servers.console");
  return (
    <header className="flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-console-foreground/10 px-4 py-3 font-sans">
      <div className="flex min-w-0 items-center gap-2 whitespace-nowrap">
        <TerminalSquare className="size-4 text-console-foreground/60" aria-hidden="true" />
        <h2 className="text-sm font-semibold text-console-foreground">{t("title")}</h2>
        <span className="text-xs text-console-foreground/55 tabular-nums">{t("lines", { count })}</span>
        {reconnecting && (
          <span role="status" className="flex items-center gap-1.5 text-xs text-warning">
            <span className="size-1.5 animate-pulse rounded-full bg-warning motion-reduce:animate-none" aria-hidden="true" />
            {t("reconnecting")}
          </span>
        )}
      </div>
      <div className="flex min-w-0 grow basis-full flex-wrap items-center justify-between gap-2 @3xl:basis-0 @3xl:justify-end">
        <label className="relative flex min-w-40 flex-1 items-center @max-md:basis-full @3xl:max-w-64">
          <Search className="pointer-events-none absolute left-2.5 size-3.5 text-console-foreground/50" aria-hidden="true" />
          <span className="sr-only">{t("search")}</span>
          <input
            type="search"
            value={query}
            onChange={(event) => onQuery(event.target.value)}
            placeholder={t("search")}
            spellCheck={false}
            className="h-8 w-full rounded-md border border-console-foreground/10 bg-console-foreground/5 pr-2 pl-8 text-base text-console-foreground placeholder:text-console-foreground/45 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none md:text-xs"
          />
        </label>
        <div role="group" aria-label={t("levels.label")} className="flex rounded-md border border-console-foreground/10 p-0.5">
          {LEVELS.map((value) => (
            <button
              key={value}
              type="button"
              aria-pressed={level === value}
              onClick={() => onLevel(value)}
              className={cn(
                "h-6.5 rounded px-2 text-xs text-console-foreground/65 transition-colors hover:text-console-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none motion-reduce:transition-none",
                level === value && "bg-console-foreground/10 text-console-foreground",
              )}
            >
              {t(`levels.${value}`)}
            </button>
          ))}
        </div>
        <Button
          type="button"
          size="sm"
          variant="outline"
          disabled={!onDownload}
          onClick={onDownload ?? undefined}
          aria-label={t("downloadLabel")}
          className="border-console-foreground/10 bg-transparent text-console-foreground hover:bg-console-foreground/10"
        >
          <Download aria-hidden="true" />
          <span className="@max-xl:sr-only">{t("download")}</span>
        </Button>
      </div>
    </header>
  );
}
