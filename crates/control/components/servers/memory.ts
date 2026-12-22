/** `2048` → `2 GiB`, `1536` → `1536 MiB`. */
export function formatMemory(mb: number): string {
  return mb % 1024 === 0 ? `${mb / 1024} GiB` : `${mb} MiB`;
}

// What a game needs with a few friends on it, in MiB, by its name; the first match counts.
const SUGGESTED: [RegExp, number][] = [
  [/forge|tekkit|b-team|blightfall|\d pack|ketting|ftb|modrinth/i, 6144],
  [/fabric|quilt/i, 4096],
  [/velocity|bungee|waterfall|viaproxy|limbo|cuberite/i, 1024],
  [/\bark\b|soulmask|the front|starrupture|myth of empires/i, 12288],
  [/palworld|rust\b|enshrouded/i, 16384],
  [/satisfactory|7 days|v rising|dayz|pixark|empyrion|space engineers|abiotic|dragonwilds|nightingale|sons of|the isle|path of titans/i, 8192],
  [/smalland|humanitz|night of the dead|no one survived|squad|post scriptum|windrose|voyagers|qanga|tarkov|skyrim|return to moria|frozen flame|terratech/i, 8192],
  [/valheim|zomboid|garry|counter|cs2|insurgency|arma\b|left 4|team fortress|black mesa|sourcecoop|killing floor|mordhau|holdfast/i, 4096],
  [/\beco\b|the forest|astroneer|icarus|conan|vintage story|stationeers|stormworks|unturned|barotrauma|avorion|fivem|redm/i, 4096],
  [/cryofall|hurtworld|longvinter|plains of pain|subnautica|zombie survival|ground branch|midnight ghost|harsh doorstop|pavlov|venice/i, 4096],
  [/astro colony|cubic odyssey|foundry$|core keeper|rising world|solace|brickadia|nova-life|resonite|wurm/i, 4096],
  [/colony survival|swords|risk of rain|the bus|wreckfest|truck simulator|assetto|iosoccer|nmrih|fof|the ship|scp/i, 4096],
  [/teamspeak|mumble/i, 512],
  [/openra|openttd|openrct2|ddrace|assaultcube|xonotic|et legacy|quake|soldat|hlds|sven|classicube|clone hero|mindustry|openmp/i, 1024],
];

/** The memory a new server of `game` starts with, within the instance's bounds. */
export function suggestedMemory(game: string, limits: { min: number; max: number; default: number }): number {
  const mb = SUGGESTED.find(([pattern]) => pattern.test(game))?.[1] ?? limits.default;
  return Math.min(limits.max, Math.max(limits.min, mb));
}
