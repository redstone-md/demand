import { useCallback } from "react";

/**
 * Leaves the pull down to the drawer around a scroller while there is nothing above to scroll to.
 * Without it the browser takes every vertical drag on the scroller for itself. Safari does not
 * know `pan-down` and keeps its default; Vaul handles that browser on its own.
 */
export function usePullFromTop() {
  return useCallback((node: HTMLElement | null) => {
    if (!node) return;
    const update = () => {
      node.style.touchAction = "";
      if (node.scrollHeight <= node.clientHeight) node.style.touchAction = "none";
      else if (node.scrollTop <= 0) node.style.touchAction = "pan-down";
    };
    const sizes = new ResizeObserver(update);
    sizes.observe(node);
    for (const child of node.children) sizes.observe(child);
    node.addEventListener("scroll", update, { passive: true });
    update();
    return () => {
      sizes.disconnect();
      node.removeEventListener("scroll", update);
    };
  }, []);
}
