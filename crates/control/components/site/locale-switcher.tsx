import { Languages } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useI18n, usePathname, useSearchParams } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { localeNames } from "@/lib/i18n/messages";

/** Switches the URL's locale prefix; volt remembers the choice in the `VOLT_LOCALE` cookie. */
export function LocaleSwitcher() {
  const t = useTranslations("nav");
  const { locale, locales } = useI18n();
  // The query survives the switch; the hash never reaches the server, so links rendered there cannot carry it.
  const pathname = usePathname();
  const query = useSearchParams().toString();
  const href = query ? `${pathname}?${query}` : pathname;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" aria-label={t("language")}>
          <Languages />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {locales.map((code) => (
          <DropdownMenuItem key={code} asChild disabled={code === locale}>
            <Link href={href} locale={code} lang={code}>
              {localeNames[code] ?? code}
            </Link>
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
