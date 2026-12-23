import type { PageProps } from "@volt/api";
import { Bell, Hash, Send } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { ChannelCard } from "@/components/notifications/channel-card";
import { ConnectChannel } from "@/components/notifications/connect-channel";
import { ServiceIcon } from "@/components/notifications/service-icon";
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
          { id: "telegram", label: t("services.telegram"), icon: Send },
          { id: "discord", label: t("services.discord"), icon: Hash },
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
                  <EmptyContent className="flex-row flex-wrap justify-center gap-2">
                    {SERVICES.map((kind) => (
                      <Button key={kind} variant="outline" onClick={() => onOpen(kind)}>
                        <ServiceIcon kind={kind} /> {t("connect", { service: t(`services.${kind}`) })}
                      </Button>
                    ))}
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
            {SERVICES.map((kind) => (
              <Pane key={kind} bare open={open === kind}>
                <ConnectChannel kind={kind} onConnected={() => onOpen("channels")} />
              </Pane>
            ))}
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
