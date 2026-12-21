import { useRef, type PointerEvent, type ReactNode } from "react";

import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

/** Degrees a card leans towards the pointer at its edge. */
const LEAN = 7;

/** A card that leans towards the pointer, with a light that follows it. Touch and reduced motion leave it flat. */
export function Tilt({ className, children }: { className?: string; children: ReactNode }) {
  const card = useRef<HTMLDivElement>(null);
  const move = useRef<{ x: gsap.QuickToFunc; y: gsap.QuickToFunc } | null>(null);
  useGSAP(
    () => {
      const options = { duration: 0.5, ease: "power3.out" };
      move.current = { x: gsap.quickTo(card.current, "rotationY", options), y: gsap.quickTo(card.current, "rotationX", options) };
    },
    { scope: card },
  );
  const follow = (event: PointerEvent<HTMLDivElement>) => {
    if (event.pointerType !== "mouse" || !motionAllowed() || !card.current) return;
    const box = card.current.getBoundingClientRect();
    const x = (event.clientX - box.left) / box.width;
    const y = (event.clientY - box.top) / box.height;
    move.current?.x((x - 0.5) * 2 * LEAN);
    move.current?.y((0.5 - y) * 2 * LEAN);
    card.current.style.setProperty("--light", `${x * 100}% ${y * 100}%`);
  };
  const rest = () => {
    move.current?.x(0);
    move.current?.y(0);
  };
  return (
    <div className="h-full [perspective:900px]" onPointerMove={follow} onPointerLeave={rest}>
      <div ref={card} className={cn("group/tilt relative h-full [transform-style:preserve-3d]", className)}>
        {children}
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-0 rounded-[inherit] bg-[radial-gradient(circle_at_var(--light,50%_0%),rgb(255_255_255/0.16),transparent_55%)] opacity-0 transition-opacity duration-300 group-hover/tilt:opacity-100"
        />
      </div>
    </div>
  );
}
