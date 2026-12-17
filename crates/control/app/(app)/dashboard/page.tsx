import { resendVerification, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { HeroTile } from "@/components/dashboard/hero-tile";
import { WeekTile } from "@/components/dashboard/week-tile";
import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Overview" };

/**
 * The overview as a bento grid. Tiles of domains that have no module yet show what to set up; they fill in as
 * the servers, machines and storage modules land.
 */
export default function DashboardPage({ data }: PageProps<"/dashboard">) {
  const t = useTranslations("dashboard");
  const { viewer } = data;
  return (
    <div className="grid gap-3.5 md:grid-cols-2 xl:grid-cols-4">
      <HeroTile name={viewer.name}>
        {!viewer.emailVerified && (
          <div className="flex flex-col gap-3 rounded-xl border border-primary/40 bg-background/40 p-4">
            <p className="text-sm">
              <strong className="font-semibold">{t("verifyTitle")}.</strong>{" "}
              <span className="text-muted-foreground">{t("verifyText", { email: viewer.email })}</span>
            </p>
            <div>
              <ActionForm action={resendVerification} fields={[]} submit={t("verifyAgain")} variant="outline" />
            </div>
          </div>
        )}
      </HeroTile>
      <BentoTile title={t("credits.title")} action={{ href: "/machines", label: t("credits.action") }}>
        <TileEmpty>{t("credits.empty")}</TileEmpty>
      </BentoTile>
      <WeekTile />
      <BentoTile title={t("backups.title")} action={{ href: "/storage", label: t("backups.action") }}>
        <span className="text-4xl font-semibold tracking-tight tabular-nums">0</span>
        <TileEmpty>{t("backups.empty")}</TileEmpty>
      </BentoTile>
      <BentoTile title={t("servers.title")} action={{ href: "/servers", label: t("servers.action") }}>
        <TileEmpty>{t("servers.empty")}</TileEmpty>
      </BentoTile>
      <BentoTile title={t("activity.title")} className="md:col-span-2">
        <TileEmpty>{t("activity.empty")}</TileEmpty>
      </BentoTile>
    </div>
  );
}
