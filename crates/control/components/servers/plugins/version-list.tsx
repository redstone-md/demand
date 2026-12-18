import type { VersionDetail } from "@volt/api";
import { useRef, type KeyboardEvent } from "react";
import { useLocale, useTranslations } from "use-intl";

import { compactNumber, newestGameVersion, shortDate } from "@/components/servers/plugins/format";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { cn } from "@/lib/utils";

/** Versions shown before "show all". */
const FOLD = 5;

interface VersionListProps {
  versions: VersionDetail[];
  selected?: string;
  expanded: boolean;
  onSelect: (id: string) => void;
  onExpand: () => void;
}

/** The versions of a project as a radio list; the selected one stays visible when the list is folded. */
export function VersionList({ versions, selected, expanded, onSelect, onExpand }: VersionListProps) {
  const t = useTranslations("plugins.dialog");
  const locale = useLocale();
  const shown = expanded
    ? versions
    : versions.filter((version, index) => index < FOLD || version.summary.id === selected);
  const group = useRef<HTMLDivElement>(null);
  // One tab stop: the selected version, or the first when none is.
  const focusable = shown.some(({ summary }) => summary.id === selected) ? selected : shown[0]?.summary.id;

  // Arrow keys, Home and End move the choice, as in a native radio group.
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const keys: Record<string, (index: number) => number> = {
      ArrowDown: (index) => (index + 1) % shown.length,
      ArrowRight: (index) => (index + 1) % shown.length,
      ArrowUp: (index) => (index - 1 + shown.length) % shown.length,
      ArrowLeft: (index) => (index - 1 + shown.length) % shown.length,
      Home: () => 0,
      End: () => shown.length - 1,
    };
    const step = keys[event.key];
    if (!step || shown.length === 0) return;
    event.preventDefault();
    const current = shown.findIndex(({ summary }) => summary.id === focusable);
    const next = shown[step(Math.max(current, 0))].summary.id;
    onSelect(next);
    group.current?.querySelector<HTMLButtonElement>(`[data-version="${CSS.escape(next)}"]`)?.focus();
  };

  return (
    <div className="flex flex-col gap-1.5">
      <div
        ref={group}
        role="radiogroup"
        aria-label={t("versions")}
        onKeyDown={onKeyDown}
        className="flex flex-col gap-1.5"
      >
        {shown.map(({ summary, compatible }) => {
          const active = summary.id === selected;
          const type = summary.versionType in { release: 1, beta: 1, alpha: 1 } ? summary.versionType : "release";
          return (
            <button
              key={summary.id}
              type="button"
              role="radio"
              aria-checked={active}
              tabIndex={summary.id === focusable ? 0 : -1}
              data-version={summary.id}
              onClick={() => onSelect(summary.id)}
              className={cn(
                "flex w-full flex-col gap-1 rounded-lg border px-3 py-2 text-left text-sm transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
                active ? "border-primary/60 bg-primary/5" : "hover:bg-accent/40",
              )}
            >
              <span className="flex flex-wrap items-center gap-2">
                <span className="font-mono font-medium">{summary.number}</span>
                <ToneBadge tone={type === "release" ? "good" : "warn"}>{t(`types.${type}` as "types.release")}</ToneBadge>
                {newestGameVersion(summary.gameVersions) && (
                  <ToneBadge tone={compatible ? "muted" : "warn"} className="font-mono">
                    {newestGameVersion(summary.gameVersions)}
                  </ToneBadge>
                )}
                {summary.name && summary.name !== summary.number && (
                  <span className="truncate text-muted-foreground">{summary.name}</span>
                )}
              </span>
              <span className="text-xs text-muted-foreground">
                {summary.loaders.join(", ")} · {shortDate(summary.published, locale)} ·{" "}
                {t("downloads", { count: compactNumber(summary.downloads, locale) })}
              </span>
            </button>
          );
        })}
      </div>
      {!expanded && versions.length > shown.length && (
        <button type="button" onClick={onExpand} className="self-start text-sm text-link hover:underline">
          {t("showAll", { count: versions.length })}
        </button>
      )}
    </div>
  );
}
