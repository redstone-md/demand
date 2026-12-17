import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Brand } from "@/components/site/brand";
import { siteLinks } from "@/lib/nav";
import { repoUrl } from "@/lib/site";

export function SiteFooter() {
  const t = useTranslations("nav");
  return (
    <footer className="border-t border-border/60">
      <div className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-10 text-sm text-muted-foreground sm:flex-row sm:items-center">
        <Brand className="text-foreground" />
        <div className="flex flex-wrap gap-6 sm:ml-auto">
          {siteLinks.map((link) => (
            <Link key={link.href} href={link.href} className="hover:text-foreground">
              {t(link.label)}
            </Link>
          ))}
          <a href={repoUrl} className="hover:text-foreground">
            GitHub
          </a>
          <Link href="/sign-in" className="hover:text-foreground">
            {t("signIn")}
          </Link>
        </div>
      </div>
    </footer>
  );
}
