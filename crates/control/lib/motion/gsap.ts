import { useGSAP } from "@gsap/react";
import gsap from "gsap";
import { Flip } from "gsap/Flip";

gsap.registerPlugin(useGSAP, Flip);
gsap.defaults({ ease: "power3.out", duration: 0.45 });

/** Whether the reader accepts movement; every tween asks first. */
export const motionAllowed = (): boolean =>
  typeof window !== "undefined" && !window.matchMedia("(prefers-reduced-motion: reduce)").matches;

export { Flip, gsap, useGSAP };
