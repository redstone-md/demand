import { TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { formatMoment } from "@/components/machines/format";

/** Says that the cloud took a spot machine back, and when; nothing while it did not. */
export function ReclaimedNotice({ at, place }: { at?: number | null; place: "machine" | "server" }) {
  const t = useTranslations("clouds.reclaimed");
  const locale = useLocale();
  if (at == null) return null;
  return (
    <div role="status" className="flex items-start gap-2.5 rounded-xl border border-primary/40 bg-primary/10 p-3 text-sm">
      <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <div className="grid min-w-0 gap-0.5">
        <p className="font-medium">{t("title", { time: formatMoment(at, locale) })}</p>
        <p className="text-muted-foreground">{t(place)}</p>
      </div>
    </div>
  );
}
