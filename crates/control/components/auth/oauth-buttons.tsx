import type { ProviderInfo } from "@volt/api";
import { useTranslations } from "use-intl";
import { useI18n } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";

/** One button per configured provider; plain links, since the Rust route redirects to the provider. An `invite`
 * token lets the provider's account join, and be created on an invite-only instance. The page's locale comes back
 * with the callback, so the next page opens in the same language. `setup` makes the first account of the instance. */
export function OAuthButtons({ providers, next, invite, setup }: { providers: ProviderInfo[]; next?: string; invite?: string; setup?: boolean }) {
  const t = useTranslations("auth");
  const { locale, defaultLocale } = useI18n();
  if (providers.length === 0) return null;
  const params = new URLSearchParams();
  if (next) params.set("next", next);
  if (invite) params.set("invite", invite);
  if (setup) params.set("setup", "1");
  if (locale !== defaultLocale) params.set("locale", locale);
  const query = params.size > 0 ? `?${params}` : "";
  return (
    <div className="space-y-4">
      <div className="grid gap-2">
        {providers.map((provider) => (
          <Button key={provider.id} asChild variant="outline" className="w-full">
            <a href={`/auth/${provider.id}${query}`}>{t("continueWith", { provider: provider.name })}</a>
          </Button>
        ))}
      </div>
      <div className="flex items-center gap-3 text-xs text-muted-foreground">
        <span className="h-px flex-1 bg-border" />
        {t("orEmail")}
        <span className="h-px flex-1 bg-border" />
      </div>
    </div>
  );
}
