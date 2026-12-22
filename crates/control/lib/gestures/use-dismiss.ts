import { useCallback, useRef, useState } from "react";

import { useDrag, type Way } from "@/lib/gestures/use-drag";
import { gsap } from "@/lib/motion/gsap";

const PHONE = "(max-width: 39.99rem)";

/** Lets a finger push a sheet off the screen: down for a dialog on a phone, or towards the side it came from. */
export function useDismiss(axis: "x" | "y", way: Way, close: () => void) {
  const [node, setNode] = useState<HTMLElement | null>(null);
  const sheet = useRef<HTMLElement | null>(null);
  const attach = useCallback((next: HTMLElement | null) => {
    sheet.current = next;
    setNode(next);
  }, []);
  const away = (value: number) => ({ [axis]: value });
  useDrag(
    sheet,
    {
      axis,
      can: (direction) => direction === way && (axis === "x" || window.matchMedia(PHONE).matches),
      // A sheet caught on its way back, or out, is the finger's again.
      onMove: (delta) => {
        gsap.killTweensOf(sheet.current);
        gsap.set(sheet.current, away(delta * way > 0 ? delta : delta * 0.15));
      },
      onEnd: (delta, flick) => {
        const size = axis === "x" ? sheet.current?.offsetWidth : sheet.current?.offsetHeight;
        if (delta * way > 0 && size && (flick === 0 ? Math.abs(delta) > size * 0.35 : flick === way)) {
          gsap.to(sheet.current, { ...away(size * way), duration: 0.2, ease: "power2.in", onComplete: close });
        } else {
          gsap.to(sheet.current, { ...away(0), duration: 0.35, clearProps: "transform" });
        }
      },
    },
    node !== null,
  );
  return attach;
}
