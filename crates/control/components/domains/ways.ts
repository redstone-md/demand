import type { DomainPanel, DomainWay } from "@volt/api";
import type { useTranslations } from "use-intl";

/** Where a name leads that sends each player to the bridge of their country. */
export const BY_COUNTRY = "country";

/** The places players of a name by country get to: the server's first bridge, which takes everyone else, and the others. */
export const bridgesOf = (panel: DomainPanel) => panel.ways.filter((way) => way.id !== BY_COUNTRY);

/** The name of a place a server's domain can lead to. */
export const wayLabel = (way: DomainWay, t: ReturnType<typeof useTranslations<"domains.field">>) => (way.id === BY_COUNTRY ? t("wayCountry") : way.id ? t("wayBridge", { machine: way.machine ?? "" }) : t("wayMain"));
