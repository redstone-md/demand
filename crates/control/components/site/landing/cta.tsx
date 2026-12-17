import { ArrowRight } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

export function Cta() {
  const t = useTranslations("landing");
  return (
    <section className="mx-auto max-w-4xl px-6 py-28 text-center">
      <h2 className="text-3xl font-semibold tracking-tight text-balance sm:text-4xl">{t("ctaTitle")}</h2>
      <p className="mx-auto mt-4 max-w-xl text-muted-foreground">{t("ctaText")}</p>
      <Button asChild size="lg" className="mt-8">
        <Link href="/sign-up">
          {t("primary")} <ArrowRight />
        </Link>
      </Button>
    </section>
  );
}
