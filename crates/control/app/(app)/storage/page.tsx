import type { PageProps } from "@volt/api";
import { HardDrive } from "lucide-react";
import { useTranslations } from "use-intl";

import { PageHeader } from "@/components/app/page-header";
import { AddTargetTile } from "@/components/storage/add-target-tile";
import { ConnectDrivesTile } from "@/components/storage/connect-drives-tile";
import { TargetCard } from "@/components/storage/target-card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Storage" };

/** The owner's storage for snapshots: the list with space and tests, cloud drives to connect, and forms to add
 * more. The OAuth callback comes back here with `?connected=` or `?error=`. */
export default function StoragePage({ data, searchParams }: PageProps<"/storage">) {
  const t = useTranslations("storage");
  const connected = typeof searchParams.connected === "string" ? searchParams.connected : undefined;
  const error = typeof searchParams.error === "string" ? searchParams.error : undefined;
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} />
      {connected && (
        <p role="status" className="rounded-md border border-primary/40 p-3 text-sm">
          {t("connected", { name: connected })}
        </p>
      )}
      {error && (
        <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm text-danger">
          {error}
        </p>
      )}
      <div className="grid items-start gap-3.5 lg:grid-cols-3">
        <section className="grid gap-3.5 lg:col-span-2" aria-labelledby="storage-targets">
          <h2 id="storage-targets" className="font-semibold">
            {t("targets")}
          </h2>
          {data.targets.length === 0 ? (
            <Empty className="border border-dashed">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <HardDrive />
                </EmptyMedia>
                <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
                <EmptyDescription>{t("emptyText")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <ul className="grid gap-3.5 xl:grid-cols-2">
              {data.targets.map((target) => (
                <TargetCard key={target.id} target={target} />
              ))}
            </ul>
          )}
        </section>
        <div className="grid gap-3.5">
          <ConnectDrivesTile drives={data.drives} admin={data.viewer.role === "admin"} owners={data.owners} />
          <AddTargetTile owners={data.owners} />
        </div>
      </div>
    </div>
  );
}
