import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

/** More places than this are only counted, not drawn. */
const DRAWN = 12;

/** How many of a library's places are taken: "1 of 2 running" over one segment per place. */
export function PlacesBar({ running, max, className }: { running: number; max: number; className?: string }) {
  const t = useTranslations("libraries");
  return (
    <div className={cn("grid gap-2", className)}>
      <p className="text-sm font-medium tabular-nums">{t("running", { running, max })}</p>
      {max <= DRAWN && (
        <div className="flex gap-1" aria-hidden="true">
          {Array.from({ length: max }, (_, place) => (
            <span key={place} className={cn("h-1.5 flex-1 rounded-full", place < running ? "bg-primary" : "bg-muted")} />
          ))}
        </div>
      )}
    </div>
  );
}
