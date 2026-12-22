import { ArrowRight, Server } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import ShinyText from "@/components/ShinyText";
import { Button } from "@/components/ui/button";
import type { WorldIsland } from "@/components/world/types";
import { World } from "@/components/world/world";
import { deploymentDocsUrl } from "@/lib/site";

/** Servers of different games and states, one of them just waking up. */
const ISLANDS: WorldIsland[] = [
  { id: "forest", game: "Minecraft", preset: "forest", seed: "forest", state: "online" },
  { id: "cherry", game: "Minecraft", preset: "cherry", seed: "cherry", state: "busy" },
  { id: "nether", game: "Minecraft", preset: "nether", seed: "nether", state: "online" },
  { id: "snow", game: "Minecraft", preset: "snow", seed: "snow", state: "asleep" },
];

/**
 * Structure from the upstash.com hero (21st Sites): a centered oversized gradient headline, a lead,
 * a solid primary action and a gradient-bordered secondary one, with the servers floating below. Colours come from theme tokens.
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
      <World islands={ISLANDS} className="mx-auto mt-4 h-96 max-w-7xl sm:-mt-14 sm:h-[28rem]" />
    </section>
  );
}
