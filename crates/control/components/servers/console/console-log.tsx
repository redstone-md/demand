import { useVirtualizer } from "@tanstack/react-virtual";
import { ArrowDown } from "lucide-react";
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";

import type { ConsoleEntry } from "./console-buffer";
import { ConsoleRow } from "./console-row";

/** Pixels from the bottom within which the view stays stuck to the newest line. */
const STICKY_PX = 32;
/** Rows rendered beyond the visible ones, each way. */
const OVERSCAN = 20;
const ROW_ESTIMATE = 20;

interface ConsoleLogProps {
  rows: readonly ConsoleEntry[];
  /** Changes whenever the buffer does, so the list follows appends made in place. */
  version: number;
  /** Key of the newest line in the whole buffer, filtered out or not. */
  newest: number;
  label: string;
  sentenceOf: (entry: ConsoleEntry) => string;
  /** Shown in place of the rows when there are none. */
  empty: ReactNode;
}

/** The lines of the console, virtualised because rows wrap and the buffer holds thousands. Stays at the end
 * while the reader is there; otherwise counts the lines that arrived since they scrolled up. */
export function ConsoleLog({ rows, version, newest, label, sentenceOf, empty }: ConsoleLogProps) {
  const t = useTranslations("servers.console");
  const scroller = useRef<HTMLDivElement>(null);
  const stuck = useRef(true);
  const lastTop = useRef(0);
  // The newest buffer key when the reader scrolled up; rows after it are "new". Taken from the whole
  // buffer, so clearing a filter does not count older hidden rows as new.
  const [mark, setMark] = useState<number | null>(null);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => ROW_ESTIMATE,
    overscan: OVERSCAN,
    getItemKey: (index) => rows[index].key,
  });

  const toEnd = useCallback(() => {
    if (rows.length > 0) virtualizer.scrollToIndex(rows.length - 1, { align: "end" });
  }, [rows.length, virtualizer]);

  useLayoutEffect(() => {
    if (stuck.current) toEnd();
  }, [version, rows, toEnd]);

  // Rows rewrap when the panel changes width; a reader at the end stays there.
  useEffect(() => {
    const view = scroller.current;
    if (!view) return;
    const observer = new ResizeObserver(() => {
      if (stuck.current) toEnd();
    });
    observer.observe(view);
    return () => observer.disconnect();
  }, [toEnd]);

  const onScroll = () => {
    const view = scroller.current;
    if (!view) return;
    const atEnd = view.scrollHeight - view.scrollTop - view.clientHeight <= STICKY_PX;
    // Only the reader scrolling up unsticks the view; rows growing or rewrapping below do not.
    const up = view.scrollTop < lastTop.current;
    lastTop.current = view.scrollTop;
    if (atEnd === stuck.current || (!atEnd && !up)) return;
    stuck.current = atEnd;
    setMark(atEnd ? null : newest);
  };

  const follow = () => {
    stuck.current = true;
    setMark(null);
    toEnd();
  };

  let fresh = 0;
  if (mark !== null) {
    for (let i = rows.length - 1; i >= 0 && rows[i].key > mark; i--) fresh++;
  }

  return (
    <div className="relative min-h-0 flex-1">
      <div
        ref={scroller}
        role="log"
        aria-live="off"
        aria-label={label}
        tabIndex={0}
        onScroll={onScroll}
        className="absolute inset-0 overflow-y-auto overscroll-contain py-3 font-mono text-[12.5px] leading-[1.6] focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none focus-visible:ring-inset"
      >
        {rows.length === 0 ? (
          <div className="flex h-full items-center justify-center px-6 text-center font-sans text-sm text-console-foreground/60">
            {empty}
          </div>
        ) : (
          <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
            {virtualizer.getVirtualItems().map((item) => {
              const entry = rows[item.index];
              return (
                <div
                  key={item.key}
                  data-index={item.index}
                  ref={virtualizer.measureElement}
                  className="absolute top-0 left-0 w-full"
                  style={{ transform: `translateY(${item.start}px)` }}
                >
                  <ConsoleRow entry={entry} sentence={entry.kind === "system" ? sentenceOf(entry) : ""} />
                </div>
              );
            })}
          </div>
        )}
      </div>
      {mark !== null && (
        <Button
          type="button"
          size="sm"
          variant="secondary"
          onClick={follow}
          className="absolute bottom-3 left-1/2 -translate-x-1/2 rounded-full font-sans shadow-md"
        >
          <ArrowDown aria-hidden="true" />
          {fresh > 0 ? t("newLines", { count: fresh }) : t("follow")}
        </Button>
      )}
    </div>
  );
}
