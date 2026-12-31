import { Check, X } from "lucide-react";
import { useId, useMemo, useState } from "react";
import { useLocale, useTranslations } from "use-intl";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useCountryName } from "@/lib/i18n/use-country-name";
import { cn } from "@/lib/utils";

/** ISO 3166-1 alpha-2. */
const CODES =
  "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW".split(
    " ",
  );

interface CountryPickerProps {
  /** The form field, sent as codes with commas between them. */
  name: string;
  label: string;
  hint?: string;
  defaultValue?: string[];
}

/** Several countries for a form: the chosen ones as chips, and a list to search. */
export function CountryPicker({ name, label, hint, defaultValue = [] }: CountryPickerProps) {
  const t = useTranslations("servers.bridge.extra.picker");
  const locale = useLocale();
  const id = useId();
  const [chosen, setChosen] = useState(defaultValue);
  const [query, setQuery] = useState("");
  const nameOf = useCountryName();
  const countries = useMemo(() => CODES.map((code) => ({ code, name: nameOf(code) })).sort((a, b) => a.name.localeCompare(b.name, locale)), [locale, nameOf]);
  const asked = query.trim().toLocaleLowerCase(locale);
  const found = countries.filter(({ code, name: country }) => !asked || country.toLocaleLowerCase(locale).includes(asked) || code.toLowerCase() === asked);
  const toggle = (code: string) => setChosen((now) => (now.includes(code) ? now.filter((other) => other !== code) : [...now, code]));

  return (
    <div className="grid min-w-0 gap-2">
      <Label htmlFor={id}>{label}</Label>
      <input type="hidden" name={name} value={chosen.join(",")} />
      {chosen.length > 0 && (
        <ul className="flex flex-wrap gap-1.5">
          {chosen.map((code) => (
            <li key={code} className="flex max-w-full items-center rounded-full border bg-muted/60 pl-3 text-sm">
              <span className="truncate">{nameOf(code)}</span>
              <button
                type="button"
                aria-label={t("remove", { country: nameOf(code) })}
                className="grid size-8 shrink-0 place-items-center rounded-full text-muted-foreground transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                onClick={() => toggle(code)}
              >
                <X className="size-3.5" />
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="overflow-hidden rounded-lg border transition-[border-color,box-shadow] focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50">
        <Input
          id={id}
          type="search"
          value={query}
          placeholder={t("search")}
          autoComplete="off"
          aria-describedby={hint ? `${id}-hint` : undefined}
          className="rounded-none border-0 border-b shadow-none focus-visible:ring-0"
          onChange={(event) => setQuery(event.target.value)}
          // Enter takes the first match instead of sending the form.
          onKeyDown={(event) => {
            if (event.key !== "Enter") return;
            event.preventDefault();
            if (asked && found[0]) {
              toggle(found[0].code);
              setQuery("");
            }
          }}
        />
        <ul className="h-36 overflow-y-auto overscroll-contain p-1">
          {found.map(({ code, name: country }) => {
            const on = chosen.includes(code);
            return (
              <li key={code}>
                <button
                  type="button"
                  // The search and Enter reach every country without a Tab through all of them.
                  tabIndex={-1}
                  aria-pressed={on}
                  className={cn("flex min-h-9 w-full items-center gap-2 rounded-md px-2.5 text-left text-sm transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none", on && "text-link")}
                  onClick={() => toggle(code)}
                >
                  <span className="min-w-0 flex-1 truncate">{country}</span>
                  {on && <Check className="size-4 shrink-0" />}
                </button>
              </li>
            );
          })}
          {found.length === 0 && <li className="px-2.5 py-2 text-sm text-muted-foreground">{t("none")}</li>}
        </ul>
      </div>
      {hint && (
        <p id={`${id}-hint`} className="text-xs text-muted-foreground">
          {hint}
        </p>
      )}
    </div>
  );
}
