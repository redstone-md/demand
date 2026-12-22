/** What a world shows about a server: awake, asleep, on its way, or broken. */
export type WorldState = "online" | "asleep" | "busy" | "failed";

/** One floating island. */
export interface WorldIsland {
  id: string;
  /** Shown under the island when it leads somewhere. */
  name?: string;
  /** Names the game: it picks the biome. */
  game: string;
  /** Shapes the land. */
  seed: string;
  /** Colours a game without a biome of its own, as `gameHue` does elsewhere; `seed` without it. */
  tint?: string;
  /** The scene the owner chose, if any. */
  preset?: string | null;
  state: WorldState;
  href?: string;
}
