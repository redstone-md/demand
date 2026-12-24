import { useTranslations } from "use-intl";
import { useI18n } from "volt-rs/navigation";

/** A message for a friend with the one link they need to join. */
export function useInviteText(address: string) {
  const t = useTranslations("launcher.invite");
  const { locale, defaultLocale } = useI18n();
  const origin = address.includes("://") ? address : `https://${address}`;
  const link = (code: string) => `${origin}${locale === defaultLocale ? "" : `/${locale}`}/play/${code}`;
  return ({ code, name }: { code: string; name?: string | null }) => (name ? t("messageNamed", { link: link(code), name }) : t("message", { link: link(code) }));
}
