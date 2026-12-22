import { useEffect, useRef, type RefObject } from "react";

import { gsap, motionAllowed, useGSAP } from "./gsap";

/** The tabs of a server share one frame, `/servers/<id>`, which moves them and keeps their scroll places itself. */
const FRAME = /^\/(?:[a-z]{2}\/)?servers\/(?!new(?:\/|$))[^/]+/;

const sameFrame = (from: string, to: string): boolean => {
  const frame = FRAME.exec(from)?.[0];
  return frame !== undefined && frame === FRAME.exec(to)?.[0];
};

/**
 * Lets the blocks of a page rise in one after another when the reader opens it. The first page stays still, since
 * it is on screen before the script runs, and so do the tabs of one server.
 */
export function usePageReveal(scope: RefObject<HTMLElement | null>, pathname: string) {
  const last = useRef(pathname);
  useGSAP(
    () => {
      const from = last.current;
      last.current = pathname;
      if (from === pathname || sameFrame(from, pathname) || !motionAllowed() || !scope.current) return;
      const blocks = gsap.utils
        .toArray<HTMLElement>("[data-reveal], [data-reveal-group] > *", scope.current)
        // Blocks far below the fold would only delay the ones the reader sees.
        .filter((block) => block.getBoundingClientRect().top < window.innerHeight);
      if (blocks.length === 0) return;
      gsap.fromTo(
        blocks,
        { autoAlpha: 0, y: 14 },
        { autoAlpha: 1, y: 0, stagger: { amount: Math.min(0.28, blocks.length * 0.035) }, clearProps: "opacity,visibility,transform" },
      );
    },
    { scope, dependencies: [pathname] },
  );
}

/** What scrolls: the shell on a window with room, the document on a phone. */
function scrolling(shell: HTMLElement): HTMLElement {
  const own = getComputedStyle(shell).overflowY === "auto";
  return own ? shell : document.documentElement;
}

/** Opens a page at its top, and at the old place when the reader goes back. */
export function useScrollMemory(scroller: RefObject<HTMLElement | null>, pathname: string) {
  const places = useRef(new Map<string, number>());
  const last = useRef<string>(null);
  const back = useRef(false);
  useEffect(() => {
    const onPop = () => {
      back.current = true;
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);
  useEffect(() => {
    if (!scroller.current) return;
    const view = scrolling(scroller.current);
    const from = last.current;
    last.current = pathname;
    if (from === null || !sameFrame(from, pathname)) view.scrollTop = back.current ? (places.current.get(pathname) ?? 0) : 0;
    back.current = false;
    // Captured, so it hears the shell too, and either may be what scrolls after the window is resized or turned.
    const onScroll = () => {
      if (scroller.current) places.current.set(pathname, scrolling(scroller.current).scrollTop);
    };
    const options = { passive: true, capture: true };
    window.addEventListener("scroll", onScroll, options);
    return () => window.removeEventListener("scroll", onScroll, options);
  }, [scroller, pathname]);
}
