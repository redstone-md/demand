import type { RefObject } from "react";

import { useDrag, type Way } from "@/lib/gestures/use-drag";
import { gsap, motionAllowed } from "@/lib/motion/gsap";

interface SwipeOptions {
  /** Whether there is something on that side: `1` is the next one. */
  has: (step: Way) => boolean;
  onSwipe: (step: Way) => void;
}

/** Part of the width the finger must cover for a slow swipe to count. */
const REACH = 0.28;

/** Pages through neighbours with a finger: `ref` follows it, then `onSwipe` runs or it springs back. */
export function useSwipe(ref: RefObject<HTMLElement | null>, { has, onSwipe }: SwipeOptions) {
  useDrag(ref, {
    axis: "x",
    // The finger going left pulls the next one in.
    can: (way) => has(way === 1 ? -1 : 1),
    onMove: (delta) => {
      const node = ref.current;
      if (!node) return;
      gsap.killTweensOf(node);
      gsap.set(node, { x: delta * 0.85, autoAlpha: 1 - Math.min(0.5, Math.abs(delta) / node.clientWidth) });
    },
    onEnd: (delta, flick) => {
      const node = ref.current;
      if (!node) return;
      const step: Way = delta < 0 ? 1 : -1;
      const far = Math.abs(delta) > node.clientWidth * REACH;
      // A flick back cancels even a long pull.
      if (delta !== 0 && has(step) && (flick === 0 ? far : flick === -step)) {
        gsap.killTweensOf(node);
        gsap.set(node, { clearProps: "transform,opacity,visibility" });
        onSwipe(step);
      } else {
        gsap.to(node, { x: 0, autoAlpha: 1, duration: motionAllowed() ? 0.4 : 0, ease: "back.out(1.4)", clearProps: "transform,opacity,visibility" });
      }
    },
  });
}
