import type { PageProps } from "@volt/api";

import { PlayersPanel } from "@/components/servers/players/players-panel";
import { Toasts } from "@/components/servers/plugins/toasts";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Players" };

/** Who plays on the server now, and the whitelist, operators and bans of Minecraft Java. */
export default function ServerPlayersPage({ data }: PageProps<"/servers/[id]/players">) {
  const { detail, source, gap, lists } = data;
  return (
    <ServerShell server={detail.server} egg={detail.egg} tab="players">
      <Toasts>
        <PlayersPanel key={detail.server.id} server={detail.server} source={source} gap={gap} lists={lists} />
      </Toasts>
    </ServerShell>
  );
}
