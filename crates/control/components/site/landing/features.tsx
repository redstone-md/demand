import { Archive, Feather, Layers, MoonStar, Puzzle, Zap, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import SpotlightCard from "@/components/SpotlightCard";

const features: { key: "wake" | "sleep" | "backup" | "eggs" | "libraries" | "light"; icon: LucideIcon }[] = [
  { key: "wake", icon: Zap },
  { key: "sleep", icon: MoonStar },
  { key: "backup", icon: Archive },
  { key: "eggs", icon: Puzzle },
  { key: "libraries", icon: Layers },
  { key: "light", icon: Feather },
];

export function Features() {
  const t = useTranslations("landing");
  return (
    <section id="features" className="mx-auto max-w-6xl scroll-mt-20 px-6 py-24">
      <h2 className="text-3xl font-semibold tracking-tight">{t("featuresTitle")}</h2>
      <p className="mt-2 max-w-2xl text-muted-foreground">{t("featuresLead")}</p>
      <div className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {/* The card ships a fixed dark palette; theme tokens replace it through its CSS variables. */}
        {features.map(({ key, icon: Icon }) => (
          <SpotlightCard
            key={key}
            className="rounded-xl p-6 [--spotlight-card-border:var(--border)]! [--spotlight-card-surface:var(--card)]!"
            spotlightColor="color-mix(in oklch, var(--primary) 22%, transparent)"
          >
            <Icon className="size-5 text-primary" />
            <h3 className="mt-4 font-medium">{t(`features.${key}.title`)}</h3>
            <p className="mt-1 text-sm text-muted-foreground">{t(`features.${key}.text`)}</p>
          </SpotlightCard>
        ))}
      </div>
    </section>
  );
}
