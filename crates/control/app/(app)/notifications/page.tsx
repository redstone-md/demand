import type { PageProps } from "@volt/api";
import { Bell, Plus } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { SettingGrid } from "@/components/app/setting-card";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { ChannelCard } from "@/components/notifications/channel-card";
import { ConnectChannel } from "@/components/notifications/connect-channel";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Notifications" };

const SERVICES = ["telegram", "discord"] as const;

/** Where the viewer is told what happens to their servers and machines, and how to add another place. */
export default function NotificationsPage({ data }: PageProps<"/notifications">) {
  const t = useTranslations("notifications");
  return (
    <Page fill title={t("title")} description={t("lead")}>
      <SettingsPanes
        bare
        label={t("title")}
        name="notifications"
        panes={[
          { id: "channels", label: t("channels"), icon: Bell },
          { id: "connect", label: t("add"), icon: Plus, also: [...SERVICES] },
        ]}
      >
        {(open, onOpen) => (
          <>
            <Pane bare open={open === "channels"}>
              {data.channels.length === 0 ? (
                <Empty className="border border-dashed">
                  <EmptyHeader>
                    <EmptyMedia variant="icon">
                      <Bell />
                    </EmptyMedia>
                    <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
                    <EmptyDescription>{t("emptyText")}</EmptyDescription>
                  </EmptyHeader>
                  <EmptyContent>
                    <Button onClick={() => onOpen("connect")}>
                      <Plus /> {t("add")}
                    </Button>
                  </EmptyContent>
                </Empty>
              ) : (
                <ul className="grid gap-3.5 @3xl:grid-cols-2">
                  {data.channels.map((channel) => (
                    <ChannelCard key={channel.id} channel={channel} />
                  ))}
                </ul>
              )}
            </Pane>
            <Pane bare open={open === "connect"}>
              <SettingGrid>
                {SERVICES.map((kind) => (
                  <ConnectChannel key={kind} kind={kind} onConnected={() => onOpen("channels")} />
                ))}
              </SettingGrid>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
