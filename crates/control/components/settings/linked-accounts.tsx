import { unlinkAccount, type LinkedAccount, type ProviderInfo } from "@volt/api";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useI18n } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";

/** Every configured provider, with a link or unlink button. */
export function LinkedAccounts({ providers, linked }: { providers: ProviderInfo[]; linked: LinkedAccount[] }) {
  const t = useTranslations("settings.providers");
  const { locale, defaultLocale } = useI18n();
  if (providers.length === 0) {
    return <p className="text-sm text-muted-foreground">{t("none")}</p>;
  }
  // The callback comes back to the settings page in this language.
  const query = locale === defaultLocale ? "?link=1" : `?link=1&locale=${locale}`;
  return (
    <ul className="divide-y rounded-md border">
      {providers.map((provider) => {
        const account = linked.find((item) => item.provider === provider.id);
        return (
          <li key={provider.id} className="flex items-center justify-between gap-4 px-4 py-3 text-sm">
            <span>
              {provider.name}
              {account && <span className="ml-2 text-xs text-muted-foreground">{t("linked")}</span>}
            </span>
            {account ? (
              <Form action={unlinkAccount}>
                <input type="hidden" name="provider" value={provider.id} />
                <Button type="submit" variant="ghost" size="sm">
                  {t("unlink")}
                </Button>
              </Form>
            ) : (
              <Button asChild variant="outline" size="sm">
                <a href={`/auth/${provider.id}${query}`}>{t("link")}</a>
              </Button>
            )}
          </li>
        );
      })}
    </ul>
  );
}
