import type { SceneState } from "@/components/scene/types";

/** Where the server of the story is: saved away, or on one of the machines. */
export type Place = "vault" | "home" | "rented" | "cloud";
export type BeatKey = "sleep" | "wake" | "play" | "save" | "move";

export interface Beat {
  key: BeatKey;
  scene: SceneState;
  place: Place;
  /** Friends in the game. */
  friends: number;
  status: "asleep" | "waking" | "playing" | "saved";
}

export const BEATS: Beat[] = [
  { key: "sleep", scene: "asleep", place: "vault", friends: 0, status: "asleep" },
  { key: "wake", scene: "busy", place: "home", friends: 1, status: "waking" },
  { key: "play", scene: "online", place: "home", friends: 3, status: "playing" },
  { key: "save", scene: "asleep", place: "vault", friends: 0, status: "saved" },
  { key: "move", scene: "online", place: "rented", friends: 2, status: "playing" },
];

/** Seconds a part stays before the next one follows by itself. */
export const BEAT_SECONDS = 6.5;
