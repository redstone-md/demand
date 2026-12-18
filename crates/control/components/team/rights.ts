import type { Capability, Preset, RightsView } from "@volt/api";

/** Rights as the picker edits them; a stricter `RightsFields`. */
export interface RightsValue {
  preset: Preset;
  capabilities: Capability[];
  allServers: boolean;
  servers: string[];
}

/** Presets in the order the picker offers them; Owner only for those who may grant it. */
export const PRESETS: Preset[] = ["player", "operator", "admin", "co-owner", "owner", "custom"];

/** Every capability with its catalogue key, servers first. */
export const CAPABILITIES: { id: Capability; key: CapabilityKey }[] = [
  { id: "server.view", key: "serverView" },
  { id: "server.power", key: "serverPower" },
  { id: "server.console", key: "serverConsole" },
  { id: "server.files", key: "serverFiles" },
  { id: "server.settings", key: "serverSettings" },
  { id: "server.backups", key: "serverBackups" },
  { id: "server.create_delete", key: "serverCreateDelete" },
  { id: "machines.manage", key: "machinesManage" },
  { id: "clouds.manage", key: "cloudsManage" },
  { id: "storage.manage", key: "storageManage" },
  { id: "domains.manage", key: "domainsManage" },
  { id: "members.manage", key: "membersManage" },
];

export type CapabilityKey =
  | "serverView"
  | "serverPower"
  | "serverConsole"
  | "serverFiles"
  | "serverSettings"
  | "serverBackups"
  | "serverCreateDelete"
  | "machinesManage"
  | "cloudsManage"
  | "storageManage"
  | "domainsManage"
  | "membersManage";

/** Presets that reach the whole team; only owners hand them out. */
export const isOwnership = (preset: Preset) => preset === "owner" || preset === "co-owner";

/** What a new invite starts with. */
export const DEFAULT_RIGHTS: RightsValue = {
  preset: "player",
  capabilities: [],
  allServers: true,
  servers: [],
};

/** A stored grant as the form edits it. */
export const fieldsOf = (rights: RightsView): RightsValue => ({
  preset: rights.preset,
  capabilities: rights.capabilities,
  allServers: rights.allServers,
  servers: rights.servers,
});

/** The message of a failed action: the first field message of a validation error, which says what to fix. */
export const errorText = (failure: unknown) => {
  const fields = (failure as { fieldErrors?: Record<string, string[]> } | null)?.fieldErrors;
  const first = fields ? Object.values(fields).flat()[0] : undefined;
  return first ?? (failure instanceof Error ? failure.message : String(failure));
};
