const ADDRESS = /https?:\/\/[^\s"'<>`]+/g;
const PAIRS: Record<string, string> = { ")": "(", "]": "[", "}": "{" };

const count = (text: string, character: string) => text.split(character).length - 1;

/** `address` without the punctuation of the sentence around it. A closing bracket stays when it was opened inside. */
function trimmed(address: string): string {
  let end = address.length;
  while (end > 0) {
    const last = address[end - 1];
    const text = address.slice(0, end);
    const stray = PAIRS[last] ? count(text, last) > count(text, PAIRS[last]) : ".,;:!?".includes(last);
    if (!stray) break;
    end -= 1;
  }
  return address.slice(0, end);
}

/** Cuts the runs of a line where web addresses begin and end. An address that goes on through several styles gives
 * each of its parts the whole `href`. */
export function splitAddresses<T extends { text: string }>(segments: T[]): (T & { href?: string })[] {
  const line = segments.map((segment) => segment.text).join("");
  const links = [...line.matchAll(ADDRESS)]
    .map((match) => ({ start: match.index, href: trimmed(match[0]) }))
    .filter(({ href }) => /\/\/./.test(href));
  if (!links.length) return segments;
  const parts: (T & { href?: string })[] = [];
  let offset = 0;
  for (const segment of segments) {
    const end = offset + segment.text.length;
    const add = (from: number, to: number, href?: string) => {
      if (to > from) parts.push({ ...segment, text: line.slice(from, to), ...(href && { href }) });
    };
    let at = offset;
    for (const { start, href } of links) {
      const from = Math.max(start, at);
      const to = Math.min(start + href.length, end);
      if (to <= from) continue;
      add(at, from);
      add(from, to, href);
      at = to;
    }
    add(at, end);
    offset = end;
  }
  return parts;
}
