/** `2048` → `2 GiB`, `1536` → `1536 MiB`. */
export function formatMemory(mb: number): string {
  return mb % 1024 === 0 ? `${mb / 1024} GiB` : `${mb} MiB`;
}

// What a game needs with a few friends on it, in MiB, by its name; the first match counts.
const SUGGESTED: [RegExp, number][] = [
  [/neoforge|forge/i, 6144],
  [/fabric|quilt/i, 4096],
  [/velocity|bungee|waterfall/i, 1024],
  [/ark/i, 12288],
  [/palworld|rust|enshrouded/i, 16384],
  [/satisfactory|7 days|v rising|dayz/i, 8192],
  [/valheim|zomboid|garry|counter|cs2|insurgency|arma/i, 4096],
  [/teamspeak|mumble/i, 512],
];

/** The memory a new server of `game` starts with, within the instance's bounds. */
export function suggestedMemory(game: string, limits: { min: number; max: number; default: number }): number {
  const mb = SUGGESTED.find(([pattern]) => pattern.test(game))?.[1] ?? limits.default;
  return Math.min(limits.max, Math.max(limits.min, mb));
}
