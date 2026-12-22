import { useEffect, useRef, type RefObject } from "react";

/** Which way the finger goes: towards the start (left, up) or the end (right, down). */
export type Way = -1 | 1;

interface DragHandlers {
  axis: "x" | "y";
  /** Whether a drag that way means anything here; if not, an outer element may take it. */
  can: (way: Way) => boolean;
  /** The finger's path in pixels since the drag was taken. */
  onMove: (delta: number) => void;
  /** The finger left the glass. `flick` is the way of a quick movement, 0 for a slow one. */
  onEnd: (delta: number, flick: Way | 0) => void;
}

/** Movement before it is clear which way the finger goes. */
const SLOP = 8;
/** The system's own back gesture starts within this distance of the screen's side. */
const EDGE = 24;
/** Pixels per millisecond that make a flick. */
const FLICK = 0.45;

/** A finger that rests this long before it leaves makes no flick, however fast it came. */
const REST_MS = 90;

/** One gesture has one owner: the innermost element that can use it. */
let owner: object | null = null;

const scrolls = (value: string) => value === "auto" || value === "scroll";

/** Whether something between the finger and `root` scrolls along the axis by itself, or is a control that is dragged. */
function taken(target: EventTarget | null, root: HTMLElement, axis: "x" | "y"): boolean {
  for (let node = target instanceof Element ? target : null; node && node !== root; node = node.parentElement) {
    if (node.matches("input[type=range], [role=slider], [data-no-drag]")) return true;
    const style = getComputedStyle(node);
    if (axis === "x" && node.scrollWidth > node.clientWidth + 1 && scrolls(style.overflowX)) return true;
    if (axis === "y" && node.scrollTop > 0 && scrolls(style.overflowY)) return true;
  }
  return axis === "y" && root.scrollTop > 0;
}

/** Follows one finger along an axis. Scrolling, native controls and the system's edge gesture keep working. */
export function useDrag(ref: RefObject<HTMLElement | null>, handlers: DragHandlers, enabled = true) {
  const latest = useRef(handlers);
  latest.current = handlers;
  useEffect(() => {
    const root = ref.current;
    if (!root || !enabled) return;
    const me = {};
    let start: { x: number; y: number } | null = null;
    let origin = 0;
    let trail: { at: number; time: number }[] = [];

    const along = (touch: Touch) => (latest.current.axis === "x" ? touch.clientX : touch.clientY);
    const release = () => {
      start = null;
      if (owner === me) owner = null;
    };
    const onStart = (event: TouchEvent) => {
      const { axis } = latest.current;
      const touch = event.touches[0];
      if (owner === me) return cancel();
      if (event.touches.length > 1 || taken(event.target, root, axis)) return release();
      if (axis === "x" && (touch.clientX < EDGE || touch.clientX > window.innerWidth - EDGE)) return;
      start = { x: touch.clientX, y: touch.clientY };
    };
    const onMove = (event: TouchEvent) => {
      const touch = event.touches[0];
      if (!start) return;
      if (owner !== me) {
        const x = touch.clientX - start.x;
        const y = touch.clientY - start.y;
        const [own, other] = latest.current.axis === "x" ? [x, y] : [y, x];
        if (Math.hypot(x, y) < SLOP) return;
        if (owner || Math.abs(own) <= Math.abs(other) * 1.2 || !latest.current.can(own > 0 ? 1 : -1)) return release();
        owner = me;
        origin = along(touch);
        trail = [];
      }
      if (event.cancelable) event.preventDefault();
      trail = [...trail.slice(-4), { at: along(touch), time: event.timeStamp }];
      latest.current.onMove(along(touch) - origin);
    };
    const cancel = () => {
      const mine = owner === me;
      release();
      if (mine) latest.current.onEnd(0, 0);
    };
    const finish = (event: TouchEvent) => {
      const [first, last] = [trail[0], trail.at(-1)];
      const rested = !last || event.timeStamp - last.time > REST_MS;
      const speed = !rested && first && last.time > first.time ? (last.at - first.at) / (last.time - first.time) : 0;
      const delta = last ? last.at - origin : 0;
      release();
      latest.current.onEnd(delta, Math.abs(speed) < FLICK ? 0 : speed > 0 ? 1 : -1);
    };
    const onEnd = (event: TouchEvent) => (owner === me ? finish(event) : release());

    root.addEventListener("touchstart", onStart, { passive: true });
    root.addEventListener("touchmove", onMove, { passive: false });
    root.addEventListener("touchend", onEnd);
    root.addEventListener("touchcancel", cancel);
    return () => {
      cancel();
      root.removeEventListener("touchstart", onStart);
      root.removeEventListener("touchmove", onMove);
      root.removeEventListener("touchend", onEnd);
      root.removeEventListener("touchcancel", cancel);
    };
  }, [ref, enabled]);
}
