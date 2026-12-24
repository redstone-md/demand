import { ArrowRight, Package } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { SourceIcon } from "@/components/packs/source";
import { Tilt } from "@/components/motion/tilt";

/** The way from a game's server programs to its modpacks, which choose the program themselves. */
export function PackTeaser({ game }: { game: string }) {
  const t = useTranslations("packs.teaser");
  return (
    <div data-reveal>
      <Tilt className="rounded-2xl">
        <section className="group relative flex flex-wrap items-center gap-x-5 gap-y-3 overflow-hidden rounded-2xl border border-primary/40 bg-primary/15 p-5 transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary">
          <span className="grid size-12 shrink-0 place-items-center rounded-2xl bg-primary/20 text-link">
            <Package className="size-6" aria-hidden="true" />
          </span>
          <div className="min-w-0 flex-1 basis-56">
            <h2 className="text-lg leading-tight font-semibold">
              <Link href={`/servers/new/in/${game}/packs`} className="outline-none after:absolute after:inset-0">
                {t("title")}
              </Link>
            </h2>
            <p className="mt-1 text-sm leading-relaxed text-muted-foreground">{t("text")}</p>
          </div>
          <span className="flex items-center gap-2 text-sm font-medium text-link">
            <SourceIcon source="modrinth" />
            <SourceIcon source="curseforge" />
            <SourceIcon source="ftb" />
            <SourceIcon source="technic" />
            {t("open")}
            <ArrowRight className="size-4 transition-transform group-hover:translate-x-0.5 motion-reduce:transition-none" aria-hidden="true" />
          </span>
        </section>
      </Tilt>
    </div>
  );
}
