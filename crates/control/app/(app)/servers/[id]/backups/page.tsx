import type { PageProps } from "@volt/api";

import { BackupsPanel } from "@/components/servers/backups/backups-panel";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Backups" };

/** The server's snapshots in its storage, with back up, restore and the backup settings. */
export default function ServerBackupsPage({ data }: PageProps<"/servers/[id]/backups">) {
  const { detail, settings, targets, maxKeep } = data;
  return (
    <ServerShell server={detail.server} egg={detail.egg} tab="backups">
      <BackupsPanel
        key={detail.server.id}
        server={detail.server}
        settings={settings}
        targets={targets}
        maxKeep={maxKeep}
        crashOutdated={detail.crashes.agentOutdated}
      />
    </ServerShell>
  );
}
