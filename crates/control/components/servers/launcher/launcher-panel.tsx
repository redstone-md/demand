import type { LauncherView, ServerView } from "@volt/api";
import { Palette } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { FilesCard } from "@/components/servers/launcher/files-card";
import { LauncherOff } from "@/components/servers/launcher/launcher-off";
import { PeopleCard } from "@/components/servers/launcher/people/people-card";
import { SettingsCard } from "@/components/servers/launcher/settings-card";
import { useLauncher } from "@/components/servers/launcher/use-launcher";
import { Toasts } from "@/components/servers/plugins/toasts";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";

interface LauncherPanelProps {
  server: ServerView;
  initial: LauncherView;
}

/** The Launcher tab: turning it on, what players get, and who they are. */
export function LauncherPanel({ server, initial }: LauncherPanelProps) {
  const t = useTranslations("launcher.unavailable");
  const look = useTranslations("launcher.studio");
  const { view, put, refresh } = useLauncher(server.id, initial);
  if (!view.available) {
    return (
      <Empty className="flex-1 border">
        <EmptyHeader>
          <EmptyTitle>{t("title")}</EmptyTitle>
          <EmptyDescription>{t("text")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }
  return (
    <Toasts>
      {view.enabled ? (
        <div className="grid min-h-0 flex-1 content-start gap-3.5 tall:overflow-y-auto tall:overscroll-contain @4xl:grid-cols-2 @4xl:grid-rows-[auto_minmax(14rem,1fr)] @4xl:content-stretch">
          <FilesCard server={server} view={view} onView={put} />
          <div className="flex min-w-0 flex-col @4xl:col-start-2 @4xl:min-h-0 @4xl:row-span-2 @4xl:row-start-1 @4xl:tall:overflow-y-auto @4xl:tall:overscroll-contain">
            <SettingsCard server={server} view={view} onView={put} />
          </div>
          <div className="flex min-w-0 flex-col @4xl:min-h-0">
            <PeopleCard
              people={view.people}
              address={view.address}
              onChanged={refresh}
              more={
                <Button asChild size="sm" variant="outline">
                  <Link href="/servers/launcher#look">
                    <Palette /> {look("open")}
                  </Link>
                </Button>
              }
            />
          </div>
        </div>
      ) : (
        <LauncherOff server={server} view={view} onView={put} />
      )}
    </Toasts>
  );
}
