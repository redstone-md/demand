import { packChangelog, type PackSource, type PackVersion } from "@volt/api";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { useLocale, useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { RichText } from "@/components/packs/rich-text";
import type { usePackVersions } from "@/components/packs/use-pack-versions";
import { shortDate } from "@/components/servers/plugins/format";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

interface VersionPickerProps {
  source: PackSource;
  project: string;
  list: ReturnType<typeof usePackVersions>;
  selected?: string;
  onSelect: (version: PackVersion) => void;
  /** Beside a version's name, such as "Installed". */
  mark?: (version: PackVersion) => ReactNode;
}

/** The versions of a pack to choose from; the chosen one opens to its list of changes. */
export function VersionPicker({ source, project, list, selected, onSelect, mark }: VersionPickerProps) {
  const t = useTranslations("packs");
  const locale = useLocale();
  const { versions, error } = list;
  if (!versions) {
    return error ? (
      <Failed message={error} onRetry={list.retry} />
    ) : (
      <div role="status" className="grid gap-2">
        <span className="sr-only">{t("loading")}</span>
        {Array.from({ length: 5 }, (_, index) => (
          <Skeleton key={index} className="h-14 rounded-xl" />
        ))}
      </div>
    );
  }
  if (versions.length === 0) return <p className="text-sm text-muted-foreground">{t("details.noVersions")}</p>;
  return (
    <div className="grid gap-2">
      <div role="radiogroup" aria-label={t("details.versions")} className="grid gap-2">
        {versions.map((version) => {
          const active = version.id === selected;
          const channel = version.channel === "beta" || version.channel === "alpha" ? version.channel : "release";
          return (
            <div key={version.id} className={cn("min-w-0 overflow-hidden rounded-xl border transition-colors", active ? "border-primary/60 bg-primary/5" : "hover:border-primary/40")}>
              <label className="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1.5 px-4 py-3 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50">
                <input type="radio" name="pack-version" value={version.id} checked={active} onChange={() => onSelect(version)} className="size-4 shrink-0 accent-primary" />
                <span className="min-w-0 flex-1 basis-40 truncate text-sm font-medium" title={version.name}>
                  {version.name}
                </span>
                <span className="flex flex-wrap items-center gap-1.5">
                  {mark?.(version)}
                  {channel !== "release" && <ToneBadge tone="warn">{t(`details.channels.${channel}`)}</ToneBadge>}
                  {version.loaders.map((loader) => (
                    <Badge key={loader} variant="secondary">
                      {t(`loaders.${loader}`)}
                    </Badge>
                  ))}
                  {version.gameVersions[0] && (
                    <Badge variant="outline" className="font-mono font-normal">
                      {version.gameVersions[0]}
                    </Badge>
                  )}
                  {version.published && <span className="text-xs text-muted-foreground tabular-nums">{shortDate(version.published, locale)}</span>}
                </span>
              </label>
              {active && <Changes source={source} project={project} version={version.id} />}
            </div>
          );
        })}
      </div>
      {error && <Failed message={error} onRetry={list.retry} />}
      {list.hasMore && !error && (
        <Button variant="outline" size="sm" className="justify-self-center" disabled={list.loading} onClick={list.more}>
          {list.loading && <CubeSpinner />} {t("details.moreVersions")}
        </Button>
      )}
    </div>
  );
}

function Failed({ message, onRetry }: { message: string; onRetry: () => void }) {
  const t = useTranslations("packs");
  return (
    <div role="alert" className="flex flex-wrap items-center justify-between gap-3 rounded-xl border px-4 py-3 text-sm text-danger">
      {message}
      <Button size="sm" variant="outline" onClick={onRetry} className="text-foreground">
        {t("retry")}
      </Button>
    </div>
  );
}

/** What changed in a version, asked for only when it is chosen. */
function Changes({ source, project, version }: { source: PackSource; project: string; version: string }) {
  const t = useTranslations("packs.details");
  const actionMessage = useActionMessage();
  const [html, setHtml] = useState<string>();
  const [error, setError] = useState<string>();
  const asked = useRef<string>(undefined);
  useEffect(() => {
    if (asked.current === version) return;
    asked.current = version;
    packChangelog({ source, project, version })
      .then((found) => setHtml(found.html))
      .catch((failure) => setError(actionMessage(failure)));
  }, [source, project, version]);
  return (
    <section aria-label={t("changes")} className="border-t px-4 py-3">
      <h4 className="mb-2 text-xs font-medium text-muted-foreground">{t("changes")}</h4>
      {error ? (
        <p className="text-sm text-danger">{error}</p>
      ) : html === undefined ? (
        <Skeleton className="h-16" />
      ) : html.trim() ? (
        <RichText html={html} className="max-h-72 overflow-y-auto" />
      ) : (
        <p className="text-sm text-muted-foreground">{t("noChanges")}</p>
      )}
    </section>
  );
}
