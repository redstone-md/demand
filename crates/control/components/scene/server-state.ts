import type { ServerView } from "@volt/api";

import { isTransitional, runLabel } from "@/components/servers/run-badge";

import type { SceneState } from "./types";

/** The look of a server's run state, for its banner. */
export function sceneState(server: Pick<ServerView, "machineId" | "run">): SceneState {
  const label = runLabel(server);
  if (label === "online" || label === "failed") return label;
  return isTransitional(label) ? "busy" : "asleep";
}
