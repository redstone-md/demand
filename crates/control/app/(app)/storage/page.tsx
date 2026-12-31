import type { PageProps } from "@volt/api";
import { Archive, HardDrive, Plus } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { ServerError } from "@/components/app/server-error";
import { SettingGrid } from "@/components/app/setting-card";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { AddTargetTile } from "@/components/storage/add-target-tile";
import { ConnectDrivesTile } from "@/components/storage/connect-drives-tile";
import { TargetCard } from "@/components/storage/target-card";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Storage" };

/** The owner's storage for snapshots: the list with space and tests, cloud drives to connect, and forms to add
 * more. The OAuth callback comes back here with `?connected=` or `?error=`. */
export default function StoragePage({ data, searchParams }: PageProps<"/storage">) {
  const t = useTranslations("storage");
  const connected = typeof searchParams.connected === "string" ? searchParams.connected : undefined;
  const error = typeof searchParams.error === "string" ? searchParams.error : undefined;
  return (
    <Page fill title={t("title")} description={t("lead")}>
      {connected && (
        <p role="status" className="rounded-md border border-primary/40 p-3 text-sm">
          {t("connected", { name: connected })}
        </p>
      )}
      <ServerError message={error} />
      <SettingsPanes
        bare
        label={t("title")}
        name="storage"
        panes={[
          { id: "targets", label: t("targets"), icon: Archive },
          { id: "add", label: t("add.title"), icon: Plus, also: ["drives"] },
        ]}
      >
        {(open, onOpen) => (
          <>
            <Pane bare open={open === "targets"}>
              {data.targets.length === 0 ? (
                <Empty className="border border-dashed">
                  <EmptyHeader>
                    <EmptyMedia variant="icon">
                      <HardDrive />
                    </EmptyMedia>
                    <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
                    <EmptyDescription>{t("emptyText")}</EmptyDescription>
                  </EmptyHeader>
                  <EmptyContent>
                    <Button onClick={() => onOpen("add")}>
                      <Plus /> {t("add.title")}
                    </Button>
                  </EmptyContent>
                </Empty>
              ) : (
                <ul className="grid gap-3.5 @2xl:grid-cols-2 @4xl:grid-cols-3">
                  {data.targets.map((target) => (
                    <TargetCard key={target.id} target={target} />
                  ))}
                </ul>
              )}
            </Pane>
            <Pane bare open={open === "add"}>
              <SettingGrid className="items-start @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
                <ConnectDrivesTile drives={data.drives} admin={data.viewer.role === "admin"} owners={data.owners} />
                <AddTargetTile owners={data.owners} />
              </SettingGrid>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
