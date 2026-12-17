import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

/**
 * Memory of the owner's machines, at the foot of the sidebar. Until the machines module reports usage it shows
 * an empty bar and the way to connect the first machine.
 */
export function SidebarCapacity() {
  const t = useTranslations("nav");
  return (
    <div className="flex flex-col gap-2.5 rounded-xl border bg-card p-3.5 group-data-[collapsible=icon]:hidden">
      <div className="flex items-baseline justify-between gap-2 text-sm">
        <span className="font-semibold">{t("capacityTitle")}</span>
        <Link href="/machines" className="text-xs text-link underline-offset-4 hover:underline">
          {t("capacityAction")}
        </Link>
      </div>
      <div className="h-1.5 rounded-full bg-muted" aria-hidden="true" />
      <span className="text-xs text-muted-foreground">{t("capacityEmpty")}</span>
    </div>
  );
}
