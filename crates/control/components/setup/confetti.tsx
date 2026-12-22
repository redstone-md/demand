import { useRef } from "react";

import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";

const PIECES = 56;
const COLORS = ["bg-ring", "bg-chart-2", "bg-chart-3", "bg-chart-4", "bg-white"];

/** One burst of small blocks; nothing with reduced motion. */
export function Confetti() {
  const host = useRef<HTMLDivElement>(null);
  useGSAP(
    () => {
      if (!motionAllowed()) return;
      for (const piece of Array.from(host.current!.children)) {
        const angle = gsap.utils.random(-Math.PI * 0.95, -Math.PI * 0.05);
        const force = gsap.utils.random(160, 460);
        const from = { x: 0, y: 0, opacity: 1, scale: gsap.utils.random(0.6, 1.4) };
        gsap
          .timeline({ delay: 0.35 })
          .fromTo(piece, from, { x: Math.cos(angle) * force, y: Math.sin(angle) * force, rotation: gsap.utils.random(-360, 360), duration: 0.9, ease: "power3.out" })
          .to(piece, { y: "+=420", rotation: "+=180", opacity: 0, duration: gsap.utils.random(1.2, 2.2), ease: "power1.in" }, "-=0.2");
      }
    },
    { scope: host },
  );
  return (
    <div ref={host} aria-hidden="true" className="pointer-events-none absolute inset-0 grid place-items-center [&>*]:col-start-1 [&>*]:row-start-1">
      {Array.from({ length: PIECES }, (_, index) => (
        <span key={index} className={`size-2.5 rounded-[2px] opacity-0 ${COLORS[index % COLORS.length]}`} />
      ))}
    </div>
  );
}
