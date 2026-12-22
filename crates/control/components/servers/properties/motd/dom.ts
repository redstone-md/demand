import { hexOf, PLAIN, readRuns, tidy, type Run, type Style } from "./motd";

/** What the browser puts into an empty element to hold the caret. */
const HOLDERS = /[\u200b\n\r]/g;

/** One span a run; the style travels in an attribute, so text typed inside it belongs to it. */
export function draw(root: HTMLElement, runs: readonly Run[]) {
  root.replaceChildren(
    ...runs.map(({ text, style }) => {
      const span = document.createElement("span");
      span.dataset.style = JSON.stringify(style);
      span.className = "motd-run";
      if (style.obfuscated) span.dataset.obfuscated = "";
      span.style.color = hexOf(style);
      span.style.fontWeight = style.bold ? "800" : "";
      span.style.fontStyle = style.italic ? "italic" : "";
      span.style.textDecorationLine = [style.underline && "underline", style.strike && "line-through"].filter(Boolean).join(" ");
      span.textContent = text;
      return span;
    }),
  );
}

/** Whether `root` still shows `runs` as they were drawn; the browser puts elements of its own into it at times. */
export const drawn = (root: HTMLElement, runs: readonly Run[]) =>
  root.childNodes.length === runs.length &&
  [...root.childNodes].every(
    (node, index) => node instanceof HTMLElement && node.dataset.style === JSON.stringify(runs[index].style) && node.childElementCount === 0 && node.textContent === runs[index].text,
  );

/** The runs as the browser left them after an edit. Codes somebody typed or pasted work too. */
export function read(root: HTMLElement): Run[] {
  const runs: Run[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const text = (walker.currentNode.textContent ?? "").replace(HOLDERS, "").replaceAll("\u00a0", " ");
    const holder = walker.currentNode.parentElement?.closest<HTMLElement>("[data-style]");
    const style = holder && root.contains(holder) ? (JSON.parse(holder.dataset.style ?? "null") as Style) : (runs.at(-1)?.style ?? PLAIN);
    runs.push(...readRuns(text, style).runs);
  }
  return tidy(runs);
}

export interface Selected {
  from: number;
  to: number;
}

/** The selection in characters, when it lies in `root`. */
export function selected(root: HTMLElement): Selected | null {
  const selection = document.getSelection();
  if (!selection?.rangeCount) return null;
  const range = selection.getRangeAt(0);
  if (!root.contains(range.startContainer) || !root.contains(range.endContainer)) return null;
  const before = range.cloneRange();
  before.selectNodeContents(root);
  before.setEnd(range.startContainer, range.startOffset);
  const from = before.toString().replace(HOLDERS, "").length;
  return { from, to: from + range.toString().replace(HOLDERS, "").length };
}

export function select(root: HTMLElement, { from, to }: Selected) {
  const range = document.createRange();
  range.selectNodeContents(root);
  range.collapse(false);
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  let at = 0;
  let started = false;
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const length = node.textContent?.length ?? 0;
    if (!started && from <= at + length) {
      range.setStart(node, from - at);
      started = true;
    }
    if (started && to <= at + length) {
      range.setEnd(node, to - at);
      break;
    }
    at += length;
  }
  const selection = document.getSelection();
  selection?.removeAllRanges();
  selection?.addRange(range);
}
