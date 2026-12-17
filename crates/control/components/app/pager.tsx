import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface PagerProps {
  page: number;
  pages: number;
  /** The URL of another page, keeping the list's filters. */
  href: (page: number) => string;
  className?: string;
}

/** "Page 2 of 5" with previous and next links; renders nothing for a single page. */
export function Pager({ page, pages, href, className }: PagerProps) {
  const t = useTranslations("common");
  if (pages <= 1) return null;
  const label = t("page", { page, pages });
  return (
    <nav aria-label={label} className={cn("flex items-center justify-end gap-2 text-sm", className)}>
      <span className="text-muted-foreground">{label}</span>
      {page > 1 && (
        <Button asChild variant="outline" size="sm">
          <Link href={href(page - 1)}>{t("previous")}</Link>
        </Button>
      )}
      {page < pages && (
        <Button asChild variant="outline" size="sm">
          <Link href={href(page + 1)}>{t("next")}</Link>
        </Button>
      )}
    </nav>
  );
}
