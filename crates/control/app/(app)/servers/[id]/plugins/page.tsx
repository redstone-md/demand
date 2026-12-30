import type { PageProps } from "@volt/api";

import { BentoTile } from "@/components/app/bento-tile";
import { PackInvite } from "@/components/packs/pack-invite";
import { ServerPack } from "@/components/packs/server-pack";
import { AwayServer } from "@/components/servers/plugins/away-server";
import { FrameworkChoice } from "@/components/servers/plugins/framework-choice";
import { PluginsPanel } from "@/components/servers/plugins/plugins-panel";
import { UnsupportedServer } from "@/components/servers/plugins/unsupported-server";

export const metadata = { title: "Plugins" };

/** The server's plugins or mods: the installed files and the catalog. */
export default function ServerPluginsPage({ data }: PageProps<"/servers/[id]/plugins">) {
  const { detail, platform, framework, away, alternatives, maxUpload, maxPart } = data;
  const pack = (detail.pack || detail.takesPacks) && (
    <BentoTile>{detail.pack ? <ServerPack serverId={detail.server.id} pack={detail.pack} /> : <PackInvite serverId={detail.server.id} />}</BentoTile>
  );
  if (framework && !platform) {
    return <FrameworkChoice serverId={detail.server.id} current={framework} allowed={detail.server.capabilities.includes("server.settings")} />;
  }
  if (platform && away) {
    return (
      <div className="grid gap-4">
        {pack}
        <AwayServer server={detail.server} />
      </div>
    );
  }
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
        online={detail.server.run?.phase === "online"}
      />
    </div>
  );
}
