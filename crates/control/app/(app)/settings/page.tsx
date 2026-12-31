import { changePassword, deleteAccount, updateProfile, type PageProps } from "@volt/api";
import { Bell, Bot, CirclePlay, KeyRound, Link2, Lock, MonitorSmartphone, Plug, SlidersHorizontal, Smartphone, TriangleAlert, UserRound } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { ServerError } from "@/components/app/server-error";
import { SettingCard, SettingGrid } from "@/components/app/setting-card";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { ActionForm } from "@/components/forms/action-form";
import { InstallPanel } from "@/components/pwa/install-panel";
import { ApiTokens } from "@/components/settings/api-tokens";
import { ConnectedApps } from "@/components/settings/connected-apps";
import { LinkedAccounts } from "@/components/settings/linked-accounts";
import { SessionsList } from "@/components/settings/sessions-list";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Settings" };

/** The viewer's account in a few sections of cards: who they are, how they sign in, what acts for them, and the app. */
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
        bare
        label={t("title")}
        name="account-settings"
        panes={[
          { id: "profile", label: t("profile.title"), icon: UserRound, also: ["password"] },
          { id: "access", label: t("sections.access"), icon: KeyRound, also: ["providers", "devices"] },
          { id: "programs", label: t("sections.programs"), icon: Plug, also: ["connections", "apiTokens"] },
          { id: "app", label: t("sections.app"), icon: SlidersHorizontal, also: ["notifications", "help"] },
          { id: "delete", label: t("delete.title"), icon: TriangleAlert, danger: true },
        ]}
      >
        {(open) => (
          <>
            <Pane bare open={open === "profile"}>
              <SettingGrid>
                <ActionForm
                  card
                  action={updateProfile}
                  submit={t("profile.submit")}
                  groups={[
                    {
                      id: "profile",
                      title: t("profile.title"),
                      description: t("profile.text"),
                      icon: UserRound,
                      fields: [
                        { name: "name", label: t("profile.name"), defaultValue: viewer.name, autoComplete: "name" },
                        { name: "image", label: t("profile.image"), type: "url", defaultValue: viewer.image ?? "", required: false },
                      ],
                    },
                  ]}
                />
                <ActionForm
                  card
                  action={changePassword}
                  submit={data.hasPassword ? t("password.submitChange") : t("password.submitSet")}
                  groups={[
                    {
                      id: "password",
                      title: t("password.title"),
                      description: data.hasPassword ? t("password.change") : t("password.add"),
                      icon: Lock,
                      fields: [
                        ...(data.hasPassword
                          ? [{ name: "currentPassword", label: t("password.current"), type: "password" as const, autoComplete: "current-password" }]
                          : []),
                        { name: "newPassword", label: t("password.new"), type: "password", autoComplete: "new-password" },
                      ],
                    },
                  ]}
                />
              </SettingGrid>
            </Pane>
            <Pane bare open={open === "access"}>
              <SettingGrid>
                <SettingCard icon={Link2} title={t("providers.title")} description={t("providers.text")}>
                  <LinkedAccounts providers={data.providers} linked={data.linked} />
                </SettingCard>
                <SettingCard icon={MonitorSmartphone} title={t("devices.title")} description={t("devices.text")}>
                  <SessionsList sessions={data.sessions} current={data.currentSession} />
                </SettingCard>
              </SettingGrid>
            </Pane>
            <Pane bare open={open === "programs"}>
              <SettingGrid>
                <SettingCard icon={Bot} title={tConnections("title")} description={tConnections("text")}>
                  <ConnectedApps apps={data.apps} address={data.mcpAddress} />
                </SettingCard>
                <SettingCard icon={KeyRound} title={t("apiTokens.title")} description={t("apiTokens.text")}>
                  <ApiTokens tokens={data.tokens} />
                </SettingCard>
              </SettingGrid>
            </Pane>
            <Pane bare open={open === "app"}>
              <SettingGrid>
                <SettingCard icon={Bell} title={tNotify("title")} description={tNotify("help.text")}>
                  <Button asChild variant="outline" className="justify-self-start">
                    <Link href="/notifications">
                      <Bell /> {tNotify("help.action")}
                    </Link>
                  </Button>
                </SettingCard>
                <SettingCard icon={CirclePlay} title={tHelp("title")} description={tHelp("text")}>
                  <Button asChild variant="outline" className="justify-self-start">
                    <Link href="/tour">
                      <CirclePlay /> {tHelp("action")}
                    </Link>
                  </Button>
                </SettingCard>
                <SettingCard icon={Smartphone} title={tApp("title")} description={tApp("text")} className="@3xl:col-span-2">
                  <InstallPanel />
                </SettingCard>
              </SettingGrid>
            </Pane>
            <Pane bare open={open === "delete"}>
              <SettingCard danger icon={TriangleAlert} title={t("delete.title")} description={t("delete.text")}>
                <ActionForm
                  className="max-w-md"
                  action={deleteAccount}
                  variant="destructive"
                  fields={[{ name: "confirm", label: t("delete.confirm", { email: viewer.email }), autoComplete: "off" }]}
                  submit={t("delete.submit")}
                />
              </SettingCard>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
