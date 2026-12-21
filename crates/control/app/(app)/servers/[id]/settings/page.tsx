import type { PageProps } from "@volt/api";

import { ServerShell } from "@/components/servers/server-shell";
import { ServerSettingsPanel } from "@/components/servers/settings-panel";

export const metadata = { title: "Server settings" };

/** Name, memory, placement and sleep of a server, its domain and bridge, and its deletion. */
export default function ServerSettingsPage({ data }: PageProps<"/servers/[id]/settings">) {
  return (
    <ServerShell server={data.server} egg={data.egg} tab="settings">
      <ServerSettingsPanel data={data} />
    </ServerShell>
  );
}
