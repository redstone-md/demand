import { changePassword, deleteAccount, updateProfile, type PageProps } from "@volt/api";
import { Bell, Bot, CirclePlay, KeyRound, Link2, Lock, MonitorSmartphone, Smartphone, TriangleAlert, UserRound } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { ServerError } from "@/components/app/server-error";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { InstallPanel } from "@/components/pwa/install-panel";
import { ApiTokens } from "@/components/settings/api-tokens";
import { ConnectedApps } from "@/components/settings/connected-apps";
import { LinkedAccounts } from "@/components/settings/linked-accounts";
import { SessionsList } from "@/components/settings/sessions-list";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Settings" };

export default function SettingsPage({ data, searchParams }: PageProps<"/settings">) {
  const t = useTranslations("settings");
  const tConnections = useTranslations("connections");
  const tApp = useTranslations("pwa");
  const tNotify = useTranslations("notifications");
  const tHelp = useTranslations("setup.help");
  const { viewer } = data;
  const error = typeof searchParams.error === "string" ? searchParams.error : undefined;
  return (
    <Page fill title={t("title")} description={t("lead")}>
      <ServerError message={error} />
      <SettingsPanes
        label={t("title")}
        name="account-settings"
        panes={[
          { id: "profile", label: t("profile.title"), icon: UserRound },
          { id: "password", label: t("password.title"), icon: Lock },
          { id: "providers", label: t("providers.title"), icon: Link2 },
          { id: "devices", label: t("devices.title"), icon: MonitorSmartphone },
          { id: "apiTokens", label: t("apiTokens.title"), icon: KeyRound },
          { id: "connections", label: tConnections("menu"), icon: Bot },
          { id: "notifications", label: tNotify("title"), icon: Bell },
          { id: "app", label: tApp("title"), icon: Smartphone },
          { id: "help", label: tHelp("title"), icon: CirclePlay },
          { id: "delete", label: t("delete.title"), icon: TriangleAlert, danger: true },
        ]}
      >
        {(open) => (
          <>
          <Pane open={open === "profile"}>
            <FormSection stacked icon={UserRound} title={t("profile.title")} description={t("profile.text")}>
          <ActionForm
            action={updateProfile}
            fields={[
              { name: "name", label: t("profile.name"), defaultValue: viewer.name, autoComplete: "name" },
              { name: "image", label: t("profile.image"), type: "url", defaultValue: viewer.image ?? "", required: false },
            ]}
            submit={t("profile.submit")}
          />
            </FormSection>
          </Pane>
          <Pane open={open === "password"}>
            <FormSection stacked
          icon={Lock}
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
            </FormSection>
          </Pane>
          <Pane open={open === "providers"}>
            <FormSection stacked icon={Link2} title={t("providers.title")} description={t("providers.text")}>
          <LinkedAccounts providers={data.providers} linked={data.linked} />
            </FormSection>
          </Pane>
          <Pane open={open === "devices"}>
            <FormSection stacked icon={MonitorSmartphone} title={t("devices.title")} description={t("devices.text")}>
          <SessionsList sessions={data.sessions} current={data.currentSession} />
            </FormSection>
          </Pane>
          <Pane open={open === "apiTokens"}>
            <FormSection stacked icon={KeyRound} title={t("apiTokens.title")} description={t("apiTokens.text")}>
          <ApiTokens tokens={data.tokens} />
            </FormSection>
          </Pane>
          <Pane open={open === "connections"}>
            <FormSection stacked icon={Bot} title={tConnections("title")} description={tConnections("text")}>
              <ConnectedApps apps={data.apps} address={data.mcpAddress} />
            </FormSection>
          </Pane>
          <Pane open={open === "notifications"}>
            <FormSection stacked icon={Bell} title={tNotify("title")} description={tNotify("help.text")}>
              <Button asChild className="justify-self-start">
                <Link href="/notifications">
                  <Bell /> {tNotify("help.action")}
                </Link>
              </Button>
            </FormSection>
          </Pane>
          <Pane open={open === "app"}>
            <FormSection stacked icon={Smartphone} title={tApp("title")} description={tApp("text")}>
              <InstallPanel />
            </FormSection>
          </Pane>
          <Pane open={open === "help"}>
            <FormSection stacked icon={CirclePlay} title={tHelp("title")} description={tHelp("text")}>
              <Button asChild className="justify-self-start">
                <Link href="/tour">
                  <CirclePlay /> {tHelp("action")}
                </Link>
              </Button>
            </FormSection>
          </Pane>
          <Pane open={open === "delete"}>
            <FormSection stacked icon={TriangleAlert} title={t("delete.title")} description={t("delete.text")}>
          <ActionForm
            action={deleteAccount}
            variant="destructive"
            fields={[{ name: "confirm", label: t("delete.confirm", { email: viewer.email }), autoComplete: "off" }]}
            submit={t("delete.submit")}
          />
            </FormSection>
          </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
