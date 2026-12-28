import type { PageProps } from "@volt/api";

import { BentoTile } from "@/components/app/bento-tile";
import { PackInvite } from "@/components/packs/pack-invite";
import { ServerPack } from "@/components/packs/server-pack";
import { PluginsPanel } from "@/components/servers/plugins/plugins-panel";
import { UnsupportedServer } from "@/components/servers/plugins/unsupported-server";

export const metadata = { title: "Plugins" };

/** The server's plugins or mods: installed jars and Modrinth's catalog. */
export default function ServerPluginsPage({ data }: PageProps<"/servers/[id]/plugins">) {
  const { detail, platform, alternatives, maxUpload, maxPart } = data;
  const pack = (detail.pack || detail.takesPacks) && (
    <BentoTile>{detail.pack ? <ServerPack serverId={detail.server.id} pack={detail.pack} /> : <PackInvite serverId={detail.server.id} />}</BentoTile>
  );
  if (!platform) {
    return (
      <div className="grid gap-4">
        {pack}
        <UnsupportedServer alternatives={alternatives} />
      </div>
    );
  }
  return (
    <div className="grid gap-4">
      {pack}
      <PluginsPanel
        key={detail.server.id}
        serverId={detail.server.id}
        serverName={detail.server.name}
        platform={platform}
        maxUpload={maxUpload}
        maxPart={maxPart}
      />
    </div>
  );
}
