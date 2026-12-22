import { ArrowRight, Server } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import ShinyText from "@/components/ShinyText";
import { Button } from "@/components/ui/button";
import { GameWall } from "@/components/scene/game-wall";
import { deploymentDocsUrl } from "@/lib/site";

/**
 * Structure from the upstash.com hero (21st Sites): a centered oversized gradient headline, a lead,
 * a solid primary action and a gradient-bordered secondary one, with a turning wall of games below. Colours come from theme tokens.
 */
export function Hero() {
  const t = useTranslations("landing");
  return (
    <section className="relative isolate overflow-hidden">
      <div
        aria-hidden
        className="absolute inset-x-0 top-0 -z-10 h-[36rem] bg-[radial-gradient(ellipse_60%_50%_at_50%_0%,color-mix(in_oklch,var(--primary)_28%,transparent),transparent)]"
      />
      <div className="relative z-10 mx-auto flex max-w-5xl flex-col items-center px-6 pt-16 text-center sm:pt-20">
        <span className="mb-8 rounded-full border border-border bg-background/60 px-3 py-1 text-xs backdrop-blur">
          <ShinyText text={t("badge")} speed={3} />
        </span>
        <h1 className="bg-gradient-to-b from-foreground to-foreground/55 bg-clip-text pb-2 text-5xl font-semibold tracking-tight text-balance text-transparent sm:text-7xl">
          {t("title")}
        </h1>
        <p className="mt-6 max-w-2xl text-lg text-pretty text-muted-foreground">{t("subtitle")}</p>
        <div className="mt-10 flex flex-col gap-3 sm:flex-row">
          <Button asChild size="lg" className="h-12 px-6 text-base">
            <Link href="/sign-up">
              {t("primary")} <ArrowRight />
            </Link>
          </Button>
          <span className="rounded-md bg-gradient-to-r from-primary via-primary/30 to-primary/70 p-px">
            <Button asChild size="lg" variant="ghost" className="h-[calc(3rem-2px)] w-full bg-background px-6 text-base hover:bg-accent">
              <a href={deploymentDocsUrl}>
                <Server /> {t("secondary")}
              </a>
            </Button>
          </span>
        </div>
      </div>
      <GameWall className="mt-6 h-80 sm:h-[26rem]" />
    </section>
  );
}
