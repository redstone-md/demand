/** A run of text with one style, from ANSI escapes and Minecraft § codes. */
export interface Segment {
  text: string;
  /** `#rrggbb`; absent for the default colour. */
  color?: string;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  strike?: boolean;
  obfuscated?: boolean;
}

type Style = Omit<Segment, "text">;

// xterm's 16 colours: 0-7 normal, 8-15 bright.
const ANSI = [
  "#000000", "#cd3131", "#0dbc79", "#e5e510", "#2472c8", "#bc3fbc", "#11a8cd", "#e5e5e5",
  "#666666", "#f14c4c", "#23d18b", "#f5f543", "#3b8eea", "#d670d6", "#29b8db", "#ffffff",
];

// Minecraft's colours for §0 to §f.
const MINECRAFT = [
  "#000000", "#0000aa", "#00aa00", "#00aaaa", "#aa0000", "#aa00aa", "#ffaa00", "#aaaaaa",
  "#555555", "#5555ff", "#55ff55", "#55ffff", "#ff5555", "#ff55ff", "#ffff55", "#ffffff",
];

// One alternative per kind of code: § hex colour, § code, CSI (SGR or other), OSC, any other escape.
const CODES =
  /§x(?:§[0-9a-f]){6}|§[0-9a-fk-or]|\x1b\[([0-?]*)[ -/]*([@-~])|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)?|\x1b[@-Z\\-_]?/gi;

const hex = (n: number) => n.toString(16).padStart(2, "0");
const rgb = (r: number, g: number, b: number) => `#${hex(r)}${hex(g)}${hex(b)}`;

/** The 256-colour palette: 16 named colours, a 6×6×6 cube, then 24 greys. */
function palette256(n: number): string | undefined {
  if (n < 0 || n > 255) return undefined;
  if (n < 16) return ANSI[n];
  if (n < 232) {
    const step = (v: number) => (v === 0 ? 0 : 55 + v * 40);
    const i = n - 16;
    return rgb(step(Math.floor(i / 36)), step(Math.floor(i / 6) % 6), step(i % 6));
  }
  const grey = 8 + (n - 232) * 10;
  return rgb(grey, grey, grey);
}

/** Perceived brightness, 0 to 1 (HSP model). Relative luminance would count pure red as near-black. */
function brightness(color: string): number {
  const channel = (i: number) => parseInt(color.slice(i, i + 2), 16) / 255;
  return Math.sqrt(0.299 * channel(1) ** 2 + 0.587 * channel(3) ** 2 + 0.114 * channel(5) ** 2);
}

/** Swaps colours that would vanish on the background: near-black on dark, near-white on light. */
function readable(color: string | undefined, surface: "dark" | "light"): string | undefined {
  if (!color) return undefined;
  const l = brightness(color);
  if (surface === "dark" && l < 0.3) return "#ffffff";
  if (surface === "light" && l > 0.7) return "#000000";
  return color;
}

/** Applies one SGR escape (`ESC[…m`) to `style`. Background colours are read and ignored. */
function applySgr(style: Style, params: string): Style {
  const codes = params === "" ? [0] : params.split(";").map((p) => Number(p) || 0);
  let next: Style = { ...style };
  for (let i = 0; i < codes.length; i++) {
    const code = codes[i];
    if (code === 0) next = {};
    else if (code === 1) next.bold = true;
    else if (code === 3) next.italic = true;
    else if (code === 4) next.underline = true;
    else if (code === 9) next.strike = true;
    else if (code === 22) next.bold = false;
    else if (code === 23) next.italic = false;
    else if (code === 24) next.underline = false;
    else if (code === 29) next.strike = false;
    else if (code >= 30 && code <= 37) next.color = ANSI[code - 30];
    else if (code >= 90 && code <= 97) next.color = ANSI[code - 90 + 8];
    else if (code === 39) next.color = undefined;
    else if (code === 38 || code === 48) {
      const mode = codes[i + 1];
      const color =
        mode === 5
          ? palette256(codes[i + 2])
          : mode === 2
            ? rgb(codes[i + 2] & 255, codes[i + 3] & 255, codes[i + 4] & 255)
            : undefined;
      i += mode === 5 ? 2 : mode === 2 ? 4 : 0;
      if (code === 38) next.color = color;
    }
  }
  return next;
}

/** Applies one § code to `style`; a colour resets the formatting, as in the game. */
function applySection(style: Style, code: string): Style {
  const key = code[1].toLowerCase();
  if (key === "x") return { color: `#${code.replace(/§x?/gi, "").toLowerCase()}` };
  const index = "0123456789abcdef".indexOf(key);
  if (index >= 0) return { color: MINECRAFT[index] };
  if (key === "r") return {};
  const flag = { l: "bold", m: "strike", n: "underline", o: "italic", k: "obfuscated" }[key];
  return flag ? { ...style, [flag]: true } : style;
}

/** Splits a line into styled runs. Escapes other than colours and text styles are dropped; nothing is
 * read as HTML. */
export function toSegments(line: string, surface: "dark" | "light" = "dark"): Segment[] {
  const segments: Segment[] = [];
  let style: Style = {};
  let last = 0;
  const push = (text: string) => {
    if (!text) return;
    const segment: Segment = { ...style, text, color: readable(style.color, surface) };
    if (!segment.color) delete segment.color;
    segments.push(segment);
  };
  for (const match of line.matchAll(CODES)) {
    push(line.slice(last, match.index));
    last = match.index + match[0].length;
    const code = match[0];
    if (code.startsWith("§")) style = applySection(style, code);
    else if (match[2] === "m") style = applySgr(style, match[1] ?? "");
  }
  push(line.slice(last));
  return segments;
}

/** The line without any codes, for search and downloads. */
export function stripCodes(line: string): string {
  return line.replace(CODES, "");
}
