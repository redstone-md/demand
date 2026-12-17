import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Brand } from "@/components/site/brand";
import { HeaderExtra } from "@/components/site/header-extra";
import { Button } from "@/components/ui/button";
import { siteLinks } from "@/lib/nav";

/** Header of the public pages. Signed-in visitors who open "Sign in" go straight to the dashboard. */
export function SiteHeader() {
  const t = useTranslations("nav");
  return (
    <header className="sticky top-0 z-40 border-b border-border/60 bg-background/70 backdrop-blur-xl">
      <nav className="mx-auto flex h-16 max-w-6xl items-center gap-8 px-6 text-sm">
        <Brand />
        <div className="hidden items-center gap-6 md:flex">
          {siteLinks.map((link) => (
            <Link key={link.href} href={link.href} className="text-muted-foreground transition hover:text-foreground">
              {t(link.label)}
            </Link>
          ))}
        </div>
        <div className="ml-auto flex items-center gap-2">
          <HeaderExtra />
          <Button asChild variant="ghost" size="sm" className="hidden sm:inline-flex">
            <Link href="/sign-in">{t("signIn")}</Link>
          </Button>
          <Button asChild size="sm">
            <Link href="/sign-up">{t("getStarted")}</Link>
          </Button>
        </div>
      </nav>
    </header>
  );
}
