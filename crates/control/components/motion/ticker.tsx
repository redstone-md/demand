import { useRef } from "react";

import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";

const NUMBER = /-?\d+(?:[.,]\d+)?/;

/**
 * A figure that counts from its last value to the new one. The text keeps its own format: only the first number in
 * it runs, with the same decimals, and it starts still because the page already shows it.
 */
export function Ticker({ value }: { value: string }) {
  const text = useRef<HTMLSpanElement>(null);
  const last = useRef(value);
  useGSAP(
    () => {
      const before = NUMBER.exec(last.current)?.[0];
      const after = NUMBER.exec(value)?.[0];
      const view = text.current;
      last.current = value;
      if (!view || !before || !after || before === after || !motionAllowed()) return;
      const comma = after.includes(",");
      const digits = after.split(/[.,]/)[1]?.length ?? 0;
      const run = { at: Number(before.replace(",", ".")) };
      gsap.to(run, {
        at: Number(after.replace(",", ".")),
        duration: 0.7,
        ease: "power2.out",
        onUpdate: () => {
          const shown = run.at.toFixed(digits);
          view.textContent = value.replace(NUMBER, comma ? shown.replace(".", ",") : shown);
        },
        onComplete: () => {
          view.textContent = value;
        },
      });
    },
    { dependencies: [value] },
  );
  return <span ref={text}>{value}</span>;
}
