import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import FuzzyText from "@/components/FuzzyText";
import { Button } from "@/components/ui/button";
import type { WorldIsland } from "@/components/world/types";
import { World } from "@/components/world/world";

const ISLANDS: WorldIsland[] = [{ id: "lost", game: "Minecraft", preset: "end", seed: "lost", state: "failed" }];

export const metadata = { title: "Not found", robots: { index: false } };

export default function NotFound() {
  const t = useTranslations("errors.notFound");
  return (
    <div className="flex min-h-dvh flex-col items-center justify-center gap-5 px-6 py-8 text-center">
      <World islands={ISLANDS} className="h-72 w-full max-w-2xl sm:h-96" />
      <div aria-hidden="true">
        <FuzzyText fontSize="clamp(3.5rem, 10vw, 6rem)" baseIntensity={0.15} hoverIntensity={0.4} color="#4ade80">
          404
        </FuzzyText>
      </div>
      <h1 className="text-xl font-medium">{t("title")}</h1>
      <Button asChild variant="outline">
        <Link href="/">{t("home")}</Link>
      </Button>
    </div>
  );
}
