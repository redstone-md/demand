import { useMemo, useRef, useState } from "react";

import { useSetting } from "../editor-context";
import { selected, type Selected } from "./dom";
import { LINE_WIDTH, PLAIN, readMotd, readRuns, restyle, sameStyle, styleAt, textOf, widthOf, withAlign, withRuns, writeMotd, type Align, type Line, type Run, type Style } from "./motd";

/** Spaces in front that fit beside a full line are the game's rounding, not a mistake. */
const SLACK = 4;

/** The message as two lines, with what the toolbar does to them. */
export function useMotd() {
  const setting = useSetting("motd");
  const { value, set } = setting;
  const motd = useMemo(() => readMotd(value), [value]);
  const roots = [useRef<HTMLDivElement>(null), useRef<HTMLDivElement>(null)] as const;
  const typing = useRef<Style | null>(null);
  const caret = useRef<Selected | null>(null);
  // The place the caret was last at; a button also works after the focus moved to it.
  const [place, setPlace] = useState<{ line: 0 | 1; at: Selected } | null>(null);
  const [picked, setPicked] = useState<Style | null>(null);

  const write = (index: 0 | 1, line: Line) => {
    const lines: [Line, Line] = index === 0 ? [line, motd.lines[1]] : [motd.lines[0], line];
    set(writeMotd(lines));
  };
  const now = (): { line: 0 | 1; at: Selected } | null => {
    for (const line of [0, 1] as const) {
      const root = roots[line].current;
      const at = root && document.activeElement === root && selected(root);
      if (at) return { line, at };
    }
    return place;
  };

  const style = picked ?? (place ? styleAt(motd.lines[place.line].runs, place.at.to) : PLAIN);

  /** Styles the selection, or the next typed text when there is only a caret, or everything without either. */
  const restyleWith = (change: (style: Style) => Style) => {
    const target = now();
    if (!target) {
      set(writeMotd(motd.lines.map((line) => withRuns(line, line.runs.map((run) => ({ ...run, style: change(run.style) })))) as [Line, Line]));
      return;
    }
    const { line, at } = target;
    if (at.from === at.to) {
      typing.current = change(typing.current ?? style);
      setPicked(typing.current);
      roots[line].current?.focus();
      return;
    }
    caret.current = at;
    write(line, withRuns(motd.lines[line], restyle(motd.lines[line].runs, at.from, at.to, change)));
  };

  const line = (index: 0 | 1) => ({
    root: roots[index],
    line: motd.lines[index],
    typing,
    caret,
    disabled: setting.locked,
    onRuns: (runs: Run[]) => {
      write(index, withRuns(motd.lines[index], runs));
      const root = roots[index].current;
      const at = root && selected(root);
      if (at) setPlace({ line: index, at });
    },
    onSelect: (at: Selected) => {
      const moved = place?.line !== index || place.at.from !== at.from || place.at.to !== at.to;
      if (!moved) return;
      typing.current = null;
      setPicked(null);
      setPlace({ line: index, at });
    },
    onLeave: (way: -1 | 1) => {
      const next = index + way;
      if (next === 0 || next === 1) roots[next].current?.focus();
    },
    onPaste: (text: string) => {
      const [first, second] = text.split(/\r?\n|\\n/);
      if (index !== 0 || second === undefined) return false;
      // As in the game, the second line goes on in the style the first one ends in.
      const above = readRuns(first.trim());
      const below = readRuns(second.trim(), above.end);
      set(writeMotd([withRuns(motd.lines[0], above.runs), withRuns(motd.lines[1], below.runs)]));
      return true;
    },
  });

  return {
    setting,
    lines: [line(0), line(1)] as const,
    extra: motd.extra,
    tooLong: motd.lines.map((one) => widthOf(one.runs) + Math.max(0, one.align === "left" ? one.pad * 4 : 0) > LINE_WIDTH + SLACK),
    toolbar: {
      style,
      align: motd.lines[place?.line ?? 0].align,
      onColor: (color: Style["color"]) => restyleWith((old) => ({ ...old, color })),
      onFlag: (flag: Exclude<keyof Style, "color">) => {
        const on = !style[flag];
        restyleWith((old) => ({ ...old, [flag]: on }));
      },
      onClear: () => restyleWith(() => PLAIN),
      onAlign: (align: Align) => {
        const at = now();
        if (at) write(at.line, withAlign(motd.lines[at.line], align));
        else set(writeMotd(motd.lines.map((one) => withAlign(one, align)) as [Line, Line]));
      },
    },
    empty: motd.lines.every((one) => textOf(one.runs) === ""),
    styled: motd.lines.some((one) => one.runs.some((run) => !sameStyle(run.style, PLAIN))),
  };
}
