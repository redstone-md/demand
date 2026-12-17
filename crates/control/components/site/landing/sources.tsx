import { Cloud, Clock, House, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

const sources: { key: "credits" | "hourly" | "own"; icon: LucideIcon }[] = [
  { key: "credits", icon: Cloud },
  { key: "hourly", icon: Clock },
  { key: "own", icon: House },
];

export function Sources() {
  const t = useTranslations("landing");
  return (
    <section id="how-it-works" className="border-y border-border/60 bg-card/30">
      <div className="mx-auto max-w-6xl scroll-mt-20 px-6 py-24">
        <h2 className="text-3xl font-semibold tracking-tight">{t("howTitle")}</h2>
        <p className="mt-2 max-w-2xl text-muted-foreground">{t("howLead")}</p>
        <div className="mt-10 grid gap-4 md:grid-cols-3">
          {sources.map(({ key, icon: Icon }) => (
            <Card key={key} className="bg-background">
              <CardHeader>
                <Icon className="mb-3 size-5 text-primary" />
                <CardTitle>{t(`sources.${key}.title`)}</CardTitle>
                <CardDescription>{t(`sources.${key}.text`)}</CardDescription>
              </CardHeader>
            </Card>
          ))}
        </div>
      </div>
    </section>
  );
}
