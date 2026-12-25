import type { VoiceChannel, VoicePerson } from "@volt/api";

/** The dialog that is open in the Voice tab, with what it is about. */
export type VoiceDialog =
  | { kind: "create"; parent: number; divider: boolean }
  | { kind: "edit" | "look" | "delete"; channel: VoiceChannel }
  | { kind: "message" | "kick" | "ban"; person: VoicePerson }
  | { kind: "layout" | "server" | "key" };
