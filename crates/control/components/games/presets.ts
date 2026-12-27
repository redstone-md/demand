/** The voxel scenes that ship with Demand, drawn for it; each has a banner, a cover and a block as its icon. */
export const PRESETS = ["ocean", "forest", "snow", "desert", "mesa", "cherry", "dusk", "swamp", "nether", "end"] as const;

export type Preset = (typeof PRESETS)[number];

export const isPreset = (id: string | null | undefined): id is Preset => (PRESETS as readonly string[]).includes(id ?? "");

export const presetBanner = (id: Preset) => `/presets/${id}-banner.webp`;
export const presetCover = (id: Preset) => `/presets/${id}-cover.webp`;
export const presetIcon = (id: Preset) => `/presets/${id}-icon.webp`;

// Minecraft has no store page to take art from, so each server software gets a scene of its own.
const BY_NAME: [RegExp, Preset][] = [
  [/neoforge/i, "mesa"],
  [/forge|ketting|tekkit|b-team|blightfall/i, "dusk"],
  [/fabric|quilt/i, "desert"],
  [/purpur/i, "end"],
  [/paper|spigot|bukkit|folia|canvas/i, "snow"],
  [/velocity|bungee|waterfall|viaproxy|limbo/i, "nether"],
  [/bedrock|levilamina|nukkit|pocketmine/i, "cherry"],
  [/ocean/i, "ocean"],
  [/minecraft|vanilla|sponge|curse|modrinth|ftb|technic|cuberite|^the 1\.\d+\.\d+ pack/i, "forest"],
];

/** The scene of a Minecraft server software by its egg's name; `null` for other games. */
export const presetFor = (name: string): Preset | null =>
  /terraria|unturned|mumble|teamspeak|openra|foundry/i.test(name) ? null : (BY_NAME.find(([pattern]) => pattern.test(name))?.[1] ?? null);
