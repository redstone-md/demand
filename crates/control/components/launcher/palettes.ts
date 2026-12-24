import type { Palette } from "@volt/api";

const palette = (background: string, surface: string, border: string, accent: string, text: string, muted: string): Palette => ({
  background,
  surface,
  border,
  accent,
  text,
  muted,
});

/** Ready sets of colours; the first one is the default on the server too. */
export const PALETTES = {
  emerald: palette("#0c0e0d", "#171a18", "#2a2f2c", "#34d47f", "#f4f7f5", "#98a39d"),
  ember: palette("#120d0b", "#211815", "#3a2a24", "#ff8a4c", "#fbf3ee", "#b39e94"),
  ocean: palette("#0a0f16", "#131c28", "#233245", "#4cb8ff", "#eef5fb", "#93a6b8"),
  amethyst: palette("#0f0c15", "#1c1727", "#322a44", "#b48cff", "#f5f1fc", "#a59bb8"),
  cherry: palette("#140c11", "#24161f", "#402836", "#ff7fb0", "#fdf1f6", "#b89aa8"),
  gold: palette("#0d0d0f", "#24262d", "#3a3d47", "#f2b441", "#e8e1cf", "#99948a"),
  ruby: palette("#130a0b", "#231416", "#40252a", "#ff5c63", "#fcf0f0", "#b89497"),
  snow: palette("#eef1f4", "#ffffff", "#d3d9e0", "#1c7ed6", "#15191d", "#5c6670"),
} satisfies Record<string, Palette>;

export type PaletteName = keyof typeof PALETTES;

export const COLORS = ["accent", "background", "surface", "border", "text", "muted"] as const satisfies (keyof Palette)[];

export const samePalette = (a: Palette, b: Palette) => COLORS.every((color) => a[color].toLowerCase() === b[color].toLowerCase());

/** Black or white, whichever is easier to read on `color`. */
export function inkOn(color: string): string {
  const [red, green, blue] = [1, 3, 5].map((at) => Number.parseInt(color.slice(at, at + 2), 16));
  return red * 0.299 + green * 0.587 + blue * 0.114 > 150 ? "#0b0d0c" : "#ffffff";
}
