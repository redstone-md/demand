/** The 16 colours of Minecraft formatting codes, as the client draws them; data of the game, not theme colours. */
export const MOTD_COLORS: Record<string, string> = {
  "0": "#000000",
  "1": "#0000AA",
  "2": "#00AA00",
  "3": "#00AAAA",
  "4": "#AA0000",
  "5": "#AA00AA",
  "6": "#FFAA00",
  "7": "#AAAAAA",
  "8": "#555555",
  "9": "#5555FF",
  a: "#55FF55",
  b: "#55FFFF",
  c: "#FF5555",
  d: "#FF55FF",
  e: "#FFFF55",
  f: "#FFFFFF",
};

/** Formatting codes besides colours, in the order the toolbar offers them. */
export const MOTD_STYLES = ["l", "o", "n", "m", "k", "r"] as const;

export interface MotdStyle {
  color: string;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strike: boolean;
  obfuscated: boolean;
}

export interface MotdSpan extends MotdStyle {
  text: string;
}

const PLAIN: MotdStyle = {
  color: MOTD_COLORS["7"],
  bold: false,
  italic: false,
  underline: false,
  strike: false,
  obfuscated: false,
};

/** One line of the MOTD as styled spans. A colour code resets the formatting, as in vanilla. */
function spans(line: string): MotdSpan[] {
  const result: MotdSpan[] = [];
  let style = PLAIN;
  let text = "";
  const flush = () => {
    if (text) result.push({ ...style, text });
    text = "";
  };
  for (let index = 0; index < line.length; index++) {
    const code = line[index] === "§" ? line[index + 1]?.toLowerCase() : undefined;
    if (code === undefined) {
      text += line[index];
      continue;
    }
    index++;
    flush();
    if (code in MOTD_COLORS) style = { ...PLAIN, color: MOTD_COLORS[code] };
    else if (code === "r") style = PLAIN;
    else if (code === "l") style = { ...style, bold: true };
    else if (code === "o") style = { ...style, italic: true };
    else if (code === "n") style = { ...style, underline: true };
    else if (code === "m") style = { ...style, strike: true };
    else if (code === "k") style = { ...style, obfuscated: true };
  }
  flush();
  return result;
}

/** The two lines the server list shows; `extra` when the MOTD has more, which the client drops. The file
 * spells a line break `\n`, which the reader turns into a real one; both split. */
export function motdLines(motd: string): { lines: MotdSpan[][]; extra: boolean } {
  const parts = motd.split(/\r?\n|\\n/);
  return { lines: parts.slice(0, 2).map(spans), extra: parts.length > 2 };
}

const SCRAMBLE = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#$%&";

/** Obfuscated text: same length, changing letters; `seed` changes them. */
export const scramble = (text: string, seed: number) =>
  Array.from(text, (char, index) => (char === " " ? " " : SCRAMBLE[(index * 31 + seed * 17 + char.charCodeAt(0)) % SCRAMBLE.length])).join("");
