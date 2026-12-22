import type { PageProps } from "@volt/api";

import { BentoTile } from "@/components/app/bento-tile";
import { ServerPack } from "@/components/packs/server-pack";
import { PluginsPanel } from "@/components/servers/plugins/plugins-panel";
import { UnsupportedServer } from "@/components/servers/plugins/unsupported-server";

export const metadata = { title: "Plugins" };

/** The server's plugins or mods: installed jars and Modrinth's catalog. */
export default function ServerPluginsPage({ data }: PageProps<"/servers/[id]/plugins">) {
  const { detail, platform, alternatives, maxUpload } = data;
  if (!platform) return <UnsupportedServer alternatives={alternatives} />;
  return (
    <div className="grid gap-4">
      {detail.pack && (
        <BentoTile>
          <ServerPack serverId={detail.server.id} pack={detail.pack} />
        </BentoTile>
      )}
      <PluginsPanel
        key={detail.server.id}
        serverId={detail.server.id}
        serverName={detail.server.name}
        platform={platform}
        maxUpload={maxUpload}
      />
    </div>
  );
}
