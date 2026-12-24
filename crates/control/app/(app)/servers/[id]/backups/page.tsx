import type { PageProps } from "@volt/api";

import { BackupsPanel } from "@/components/servers/backups/backups-panel";

export const metadata = { title: "Backups" };

/** The server's snapshots in its storage, with back up, restore and the backup settings. */
export default function ServerBackupsPage({ data }: PageProps<"/servers/[id]/backups">) {
  const { detail, settings, targets, maxKeep, checkOutdated } = data;
  return (
    <BackupsPanel
      key={detail.server.id}
      server={detail.server}
      settings={settings}
      targets={targets}
      maxKeep={maxKeep}
      crashOutdated={detail.crashes.agentOutdated}
      checkOutdated={checkOutdated}
    />
  );
}
