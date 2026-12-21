import { changePassword, deleteAccount, updateProfile, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { PageHeader } from "@/components/app/page-header";
import { ServerError } from "@/components/app/server-error";
import { ActionForm } from "@/components/forms/action-form";
import { ApiTokens } from "@/components/settings/api-tokens";
import { LinkedAccounts } from "@/components/settings/linked-accounts";
import { SettingsSection } from "@/components/settings/section";
import { SessionsList } from "@/components/settings/sessions-list";

export const metadata = { title: "Settings" };

export default function SettingsPage({ data, searchParams }: PageProps<"/settings">) {
  const t = useTranslations("settings");
  const { viewer } = data;
  const error = typeof searchParams.error === "string" ? searchParams.error : undefined;
  return (
    <>
      <PageHeader title={t("title")} description={t("lead")} />
      <ServerError message={error} className="mb-6" />
      <div className="grid grid-cols-1 gap-6">
        <SettingsSection title={t("profile.title")} description={t("profile.text")}>
          <ActionForm
            action={updateProfile}
            fields={[
              { name: "name", label: t("profile.name"), defaultValue: viewer.name, autoComplete: "name" },
              { name: "image", label: t("profile.image"), type: "url", defaultValue: viewer.image ?? "", required: false },
            ]}
            submit={t("profile.submit")}
          />
        </SettingsSection>
        <SettingsSection
          title={t("password.title")}
          description={data.hasPassword ? t("password.change") : t("password.add")}
        >
          <ActionForm
            action={changePassword}
            fields={[
              ...(data.hasPassword
                ? [{ name: "currentPassword", label: t("password.current"), type: "password" as const, autoComplete: "current-password" }]
                : []),
              { name: "newPassword", label: t("password.new"), type: "password", autoComplete: "new-password" },
            ]}
            submit={data.hasPassword ? t("password.submitChange") : t("password.submitSet")}
          />
        </SettingsSection>
        <SettingsSection title={t("providers.title")} description={t("providers.text")}>
          <LinkedAccounts providers={data.providers} linked={data.linked} />
        </SettingsSection>
        <SettingsSection title={t("devices.title")} description={t("devices.text")}>
          <SessionsList sessions={data.sessions} current={data.currentSession} />
        </SettingsSection>
        <SettingsSection title={t("apiTokens.title")} description={t("apiTokens.text")}>
          <ApiTokens tokens={data.tokens} />
        </SettingsSection>
        <SettingsSection danger title={t("delete.title")} description={t("delete.text")}>
          <ActionForm
            action={deleteAccount}
            variant="destructive"
            fields={[{ name: "confirm", label: t("delete.confirm", { email: viewer.email }), autoComplete: "off" }]}
            submit={t("delete.submit")}
          />
        </SettingsSection>
      </div>
    </>
  );
}
