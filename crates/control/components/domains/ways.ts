import type { DomainWay } from "@volt/api";
import type { useTranslations } from "use-intl";

/** The name of a place a server's domain can lead to. */
export const wayLabel = (way: DomainWay, t: ReturnType<typeof useTranslations<"domains.field">>) => (way.id ? t("wayBridge", { machine: way.machine ?? "" }) : t("wayMain"));
