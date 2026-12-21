import { useEffect, useRef, type RefObject } from "react";

import { gsap, motionAllowed, useGSAP } from "./gsap";

/** Pages that share one frame, such as the tabs of a server: `/servers/<id>`. */
const FRAME = /^\/(?:[a-z]{2}\/)?(?:servers|libraries|machines|games)\/(?!new(?:\/|$))[^/]+/;

const frameOf = (path: string): string | null => FRAME.exec(path)?.[0] ?? null;

/**
 * Lets the blocks of a page rise in one after another when the reader opens it. The first page stays still, since
 * it is on screen before the script runs, and moving between tabs of one server leaves the shared header alone.
 */
export function usePageReveal(scope: RefObject<HTMLElement | null>, pathname: string) {
  const last = useRef(pathname);
  useGSAP(
    () => {
      const from = last.current;
      last.current = pathname;
      if (from === pathname || !motionAllowed() || !scope.current) return;
      const shared = frameOf(from) !== null && frameOf(from) === frameOf(pathname);
      const blocks = gsap.utils
        .toArray<HTMLElement>("[data-reveal], [data-reveal-group] > *", scope.current)
        .filter((block) => !(shared && block.dataset.reveal === "frame"))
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

/** Opens a page at its top, and at the old place when the reader goes back; the shell scrolls, not the window. */
export function useScrollMemory(scroller: RefObject<HTMLElement | null>, pathname: string) {
  const places = useRef(new Map<string, number>());
  const back = useRef(false);
  useEffect(() => {
    const onPop = () => {
      back.current = true;
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);
  useEffect(() => {
    const view = scroller.current;
    if (!view) return;
    view.scrollTop = back.current ? (places.current.get(pathname) ?? 0) : 0;
    back.current = false;
    const onScroll = () => places.current.set(pathname, view.scrollTop);
    view.addEventListener("scroll", onScroll, { passive: true });
    return () => view.removeEventListener("scroll", onScroll);
  }, [scroller, pathname]);
}
