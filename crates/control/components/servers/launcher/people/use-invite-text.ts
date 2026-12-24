import { useTranslations } from "use-intl";

import { RELIC_DOWNLOAD } from "@/components/servers/launcher/relic";

/** A message for a friend with everything they need to join. */
export function useInviteText(address: string) {
  const t = useTranslations("launcher.invite");
  return ({ code, name }: { code: string; name?: string | null }) => {
    const parts = { download: RELIC_DOWNLOAD, address, code };
    return name ? t("messageNamed", { ...parts, name }) : t("message", parts);
  };
}
