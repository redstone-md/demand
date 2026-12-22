import type { ServerView } from "@volt/api";

import { isTransitional, runLabel } from "@/components/servers/run-badge";

import type { WorldIsland, WorldState } from "./types";

/** The look of a server's run state, for its island and its banner. */
export function worldState(server: Pick<ServerView, "machineId" | "run">): WorldState {
  const label = runLabel(server);
  if (label === "online" || label === "failed") return label;
  return isTransitional(label) ? "busy" : "asleep";
}

export const serverIsland = (server: ServerView): WorldIsland => ({
  id: server.id,
  name: server.name,
  game: server.eggName,
  seed: server.id,
  tint: server.eggId,
  preset: server.art.bannerPreset,
  state: worldState(server),
  href: `/servers/${server.id}`,
});
