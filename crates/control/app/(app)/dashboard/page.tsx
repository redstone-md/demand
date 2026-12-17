import { resendVerification, type PageProps } from "@volt/api";
import { ArrowRight, Boxes, Cpu, HardDrive, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { ActionForm } from "@/components/forms/action-form";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Overview" };

/** Setup order: a server needs a machine, and backups need storage before the first stop. */
const steps: { key: "machine" | "storage" | "server"; href: string; icon: LucideIcon }[] = [
  { key: "machine", href: "/machines", icon: Cpu },
  { key: "storage", href: "/storage", icon: HardDrive },
  { key: "server", href: "/servers", icon: Boxes },
];

export default function DashboardPage({ data }: PageProps<"/dashboard">) {
  const t = useTranslations("dashboard");
  const { viewer } = data;
  return (
    <>
      <PageHeader title={t("title", { name: viewer.name })} description={t("lead")} />
      {!viewer.emailVerified && (
        <Card className="mb-6 border-primary/40">
          <CardHeader>
            <CardTitle>{t("verifyTitle")}</CardTitle>
            <CardDescription>{t("verifyText", { email: viewer.email })}</CardDescription>
          </CardHeader>
          <CardContent>
            <ActionForm action={resendVerification} fields={[]} submit={t("verifyAgain")} variant="outline" />
          </CardContent>
        </Card>
      )}
      <h2 className="mb-4 text-sm font-medium text-muted-foreground">{t("stepsTitle")}</h2>
      <ol className="grid gap-4 md:grid-cols-3">
        {steps.map(({ key, href, icon: Icon }, index) => (
          <li key={key}>
            <Card className="h-full">
              <CardHeader>
                <span className="mb-2 grid size-9 place-items-center rounded-md bg-primary/10 text-primary">
                  <Icon className="size-4" />
                </span>
                <CardTitle>
                  <span className="mr-1.5 text-muted-foreground tabular-nums">{index + 1}.</span>
                  {t(`steps.${key}.title`)}
                </CardTitle>
                <CardDescription>{t(`steps.${key}.text`)}</CardDescription>
              </CardHeader>
              <CardContent className="mt-auto">
                <Button asChild variant="outline" size="sm">
                  <Link href={href}>
                    {t("open")} <ArrowRight />
                  </Link>
                </Button>
              </CardContent>
            </Card>
          </li>
        ))}
      </ol>
    </>
  );
}
