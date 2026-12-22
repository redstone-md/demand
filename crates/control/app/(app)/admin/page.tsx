import { setRegistration, type PageProps } from "@volt/api";
import { Database, HardDrive, Mail, UserPlus, Users } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { MetricTile } from "@/components/machines/metric-tile";
import { CurseForgeTile } from "@/components/settings/curseforge-tile";

export const metadata = { title: "Admin" };

export default function AdminPage({ data }: PageProps<"/admin">) {
  const t = useTranslations("admin");
  const services = [
    { label: t("database"), value: data.database, icon: Database },
    { label: t("cache"), value: data.cache, icon: HardDrive },
    { label: t("mail"), value: data.mail === "log" ? t("mailLog") : data.mail, icon: Mail },
  ];
  return (
    <Page title={t("title")} description={t("lead")}>
      <div className="grid grid-cols-2 gap-3.5 @4xl:grid-cols-4">
        <MetricTile label={t("users")} value={String(data.users)} icon={Users} />
        {services.map(({ label, value, icon }) => (
          <MetricTile key={label} label={label} value={value} icon={icon} />
        ))}
      </div>
      <div className="grid gap-3.5 @5xl:grid-cols-2">
        <section data-reveal className="rounded-2xl border bg-card p-5 @xl:p-6">
          <FormSection stacked title={t("registration.title")} description={t("registration.text")} icon={UserPlus}>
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
          </FormSection>
        </section>
        <CurseForgeTile source={data.curseforge} />
      </div>
    </Page>
  );
}
