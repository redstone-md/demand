import type { Preset } from "@/components/games/presets";

/** What a world shows about a server: awake, asleep, on its way, or broken. */
export type WorldState = "online" | "asleep" | "busy" | "failed";

/** One floating island. */
export interface WorldIsland {
  id: string;
  /** The scene its land and trees come from. */
  preset: Preset;
  /** Shapes the land. */
  seed: string;
  state: WorldState;
}
