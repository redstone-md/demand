import type { PageProps } from "@volt/api";

import { PluginsPanel } from "@/components/servers/plugins/plugins-panel";
import { UnsupportedServer } from "@/components/servers/plugins/unsupported-server";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Plugins" };

/** The server's plugins or mods: installed jars and Modrinth's catalog. */
export default function ServerPluginsPage({ data }: PageProps<"/servers/[id]/plugins">) {
  const { detail, platform, alternatives, maxUpload } = data;
  return (
    <ServerShell server={detail.server} egg={detail.egg} tab="plugins">
      {platform ? (
        <PluginsPanel
          key={detail.server.id}
          serverId={detail.server.id}
          serverName={detail.server.name}
          platform={platform}
          maxUpload={maxUpload}
        />
      ) : (
        <UnsupportedServer alternatives={alternatives} />
      )}
    </ServerShell>
  );
}
