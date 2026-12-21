import type { CountGap, PlayerSource, ServerView } from "@volt/api";
import { useState } from "react";

import { BanDialog } from "@/components/servers/players/ban-dialog";
import { ListsTile } from "@/components/servers/players/lists-tile";
import { OnlineTile } from "@/components/servers/players/online-tile";
import { usePlayerLists } from "@/components/servers/players/use-player-lists";
import { runLabel } from "@/components/servers/run-badge";
import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

interface PlayersPanelProps {
  server: ServerView;
  source?: PlayerSource | null;
  gap?: CountGap | null;
  /** Minecraft Java, for a viewer who may see its lists. */
  lists: boolean;
}

/** Players online beside the lists the game keeps of them. */
export function PlayersPanel({ server, source, gap, lists: hasLists }: PlayersPanelProps) {
  const text = useServerText();
  const label = runLabel(server);
  const running = label === "online";
  const lists = usePlayerLists(server.id, hasLists && label !== "noMachine" && label !== "machineOffline", label);
  const [banning, setBanning] = useState<string | null>(null);
  // Changes go through the console while the game runs; a stopped server's files belong to its settings.
  const command = hasLists && running && server.capabilities.includes("server.console");
  const edit = hasLists && (label === "offline" || label === "failed") && server.capabilities.includes("server.settings");
  const { pending, manage } = lists;
  return (
    <>
      <div className={cn("grid items-start gap-4", hasLists && "@4xl:grid-cols-2")}>
        <OnlineTile
          players={server.players}
          label={label}
          source={source}
          gap={gap}
          lists={lists.lists}
          actions={command ? { pending, manage, onBan: setBanning } : undefined}
        />
        {hasLists && (
          <ListsTile
            lists={lists.lists}
            error={lists.loadError && text(lists.loadError)}
            label={label}
            pending={pending}
            canAdd={command}
            canRemove={command || edit}
            manage={manage}
            onBan={setBanning}
          />
        )}
      </div>
      <BanDialog
        name={banning}
        pending={pending}
        onClose={() => setBanning(null)}
        onConfirm={async (name, reason) => {
          await manage({ action: "add", list: "bans", name, reason });
          setBanning(null);
        }}
      />
    </>
  );
}
