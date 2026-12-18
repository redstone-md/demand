import { setRegistration, type PageProps } from "@volt/api";
import { Database, HardDrive, Mail, UserPlus, Users } from "lucide-react";
import { useTranslations } from "use-intl";

import { PageHeader } from "@/components/app/page-header";
import { StatCard } from "@/components/app/stat-card";
import { ActionForm } from "@/components/forms/action-form";
import { Card, CardContent } from "@/components/ui/card";

export const metadata = { title: "Admin" };

export default function AdminPage({ data }: PageProps<"/admin">) {
  const t = useTranslations("admin");
  const services = [
    { label: t("database"), value: data.database, icon: Database },
    { label: t("cache"), value: data.cache, icon: HardDrive },
    { label: t("mail"), value: data.mail === "log" ? t("mailLog") : data.mail, icon: Mail },
  ];
  return (
    <>
      <PageHeader title={t("title")} description={t("lead")} />
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard label={t("users")} value={data.users} icon={Users} />
        {services.map(({ label, value, icon: Icon }) => (
          <Card key={label}>
            <CardContent className="space-y-3">
              <div className="flex items-center justify-between text-sm text-muted-foreground">
                {label}
                <Icon className="size-4" />
              </div>
              <p className="text-lg font-medium first-letter:uppercase">{value}</p>
            </CardContent>
          </Card>
        ))}
      </div>
      <Card className="mt-4 max-w-xl">
        <CardContent className="space-y-3">
          <div className="flex items-center justify-between text-sm text-muted-foreground">
            {t("registration.title")}
            <UserPlus className="size-4" />
          </div>
          <p className="text-sm text-muted-foreground">{t("registration.text")}</p>
          <ActionForm
            key={data.registration}
            action={setRegistration}
            fields={[
              {
                name: "registration",
                label: t("registration.label"),
                defaultValue: data.registration,
                options: [
                  { value: "invite-only", label: t("registration.inviteOnly") },
                  { value: "open", label: t("registration.open") },
                ],
              },
            ]}
            submit={t("registration.submit")}
          />
        </CardContent>
      </Card>
    </>
  );
}
