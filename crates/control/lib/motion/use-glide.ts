import { useEffect, useRef, type RefObject } from "react";

import { gsap, motionAllowed } from "./gsap";

interface Place {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Where each marker last stood, so a list that remounts with the next page still glides from there. */
const places = new Map<string, Place>();

/**
 * Moves a marker behind the current link of a list: from its last place to the new one, with a slight overshoot.
 * `list` must be the marker's offset parent; the current link carries `aria-current="page"`.
 */
export function useGlide(list: RefObject<HTMLElement | null>, key: string, active: string): RefObject<HTMLSpanElement | null> {
  const marker = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const root = list.current;
    const mark = marker.current;
    if (!root || !mark) return;
    const measure = (): Place | null => {
      const link = root.querySelector<HTMLElement>("[aria-current=page]");
      if (!link) return null;
      const a = link.getBoundingClientRect();
      const b = root.getBoundingClientRect();
      return { x: a.left - b.left + root.scrollLeft, y: a.top - b.top + root.scrollTop, width: a.width, height: a.height };
    };
    const place = measure();
    if (!place) {
      gsap.set(mark, { autoAlpha: 0 });
      return;
    }
    const from = places.get(key);
    places.set(key, place);
    if (from && motionAllowed()) {
      gsap.fromTo(mark, { ...from, autoAlpha: 1 }, { ...place, autoAlpha: 1, duration: 0.5, ease: "back.out(1.25)" });
    } else {
      gsap.set(mark, { ...place, autoAlpha: 1 });
    }
    const observer = new ResizeObserver(() => {
      const now = measure();
      const stood = places.get(key);
      if (!now || (stood && (["x", "y", "width", "height"] as const).every((side) => Math.abs(now[side] - stood[side]) < 0.5))) return;
      places.set(key, now);
      gsap.killTweensOf(mark);
      gsap.set(mark, { ...now, autoAlpha: 1 });
    });
    // The links too: their width changes when the font arrives, which moves those after them.
    observer.observe(root);
    for (const link of root.querySelectorAll("a, button")) observer.observe(link);
    return () => {
      observer.disconnect();
      gsap.killTweensOf(mark);
    };
  }, [list, key, active]);
  return marker;
}
