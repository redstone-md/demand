import type { DomainPanel } from "@volt/api";
import { useTranslations } from "use-intl";

import { bridgesOf, wayLabel } from "@/components/domains/ways";
import { useCountryName } from "@/lib/i18n/use-country-name";

/** Who goes where with a name that leads by country, and what has to be open for it. */
export function ByCountry({ panel }: { panel: DomainPanel }) {
  const t = useTranslations("domains.field");
  const country = useCountryName();
  const bridges = bridgesOf(panel);
  const ports = new Set(bridges.map((way) => way.port));
  return (
    <div className="grid gap-2 text-sm">
      <ul className="grid gap-1.5 rounded-lg border bg-muted/40 p-3">
        {bridges.map((way) => (
          <li key={way.id ?? ""} className="grid gap-x-3 sm:grid-cols-2">
            <span className="min-w-0 break-words">{way.id === null ? t("everyoneElse") : way.countries.map(country).join(", ") || t("noCountries")}</span>
            <span className="min-w-0 break-words text-muted-foreground">→ {wayLabel(way, t)}</span>
          </li>
        ))}
      </ul>
      <p className="text-muted-foreground">{t("countryText")}</p>
      {panel.services.length === 0 && ports.size > 1 && <p className="text-muted-foreground">{t("countryPorts")}</p>}
      <p className="text-xs text-muted-foreground">
        {t("countrySource")}{" "}
        <a href="https://db-ip.com" target="_blank" rel="noreferrer" className="text-link underline-offset-4 hover:underline">
          IP Geolocation by DB-IP
        </a>
      </p>
    </div>
  );
}
