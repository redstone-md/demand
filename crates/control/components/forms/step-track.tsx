import { useRef, type ReactNode } from "react";

import { useSwipe } from "@/lib/gestures/use-swipe";
import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

/** Seconds a step takes to leave; the next one starts before it is gone. */
const LEAVE = 0.3;

interface StepTrackProps {
  step: number;
  panels: { id: string; content: ReactNode }[];
  /** Asks for another step, after a swipe; it may be refused. */
  onStep: (step: number) => void;
  className?: string;
}

/**
 * One panel at a time in a frame of a fixed size; the next slides in from the right, the previous from the left.
 * All panels stay mounted, so a form holds the values of every step; hidden ones cannot be focused.
 */
export function StepTrack({ step, panels, onStep, className }: StepTrackProps) {
  const frame = useRef<HTMLDivElement>(null);
  const shown = useRef(step);
  useSwipe(frame, { has: (way) => panels[step + way] !== undefined, onSwipe: (way) => onStep(step + way) });
  useGSAP(
    () => {
      const views = Array.from(frame.current?.children ?? []);
      const from = shown.current;
      if (from === step) return;
      shown.current = step;
      const way = step > from ? 1 : -1;
      const next = views[step] as HTMLElement;
      // On a touch screen focus would open the keyboard over the step.
      const focus = () => {
        if (window.matchMedia("(pointer: fine)").matches) next.querySelector<HTMLElement>("input:is([type=text], [type=number])")?.focus({ preventScroll: true });
      };
      gsap.killTweensOf(views);
      views.forEach((view, index) => index !== from && index !== step && gsap.set(view, { autoAlpha: 0 }));
      if (!motionAllowed()) {
        gsap.set(views[from], { autoAlpha: 0 });
        gsap.set(next, { autoAlpha: 1, xPercent: 0 });
        focus();
        return;
      }
      gsap.to(views[from], { xPercent: -24 * way, autoAlpha: 0, duration: LEAVE, ease: "power2.in" });
      gsap.fromTo(next, { xPercent: 36 * way, autoAlpha: 0 }, { xPercent: 0, autoAlpha: 1, duration: 0.55, delay: LEAVE * 0.55, ease: "expo.out", onComplete: focus });
      const parts = next.querySelectorAll("[data-step-part]");
      gsap.fromTo(parts, { x: 40 * way, opacity: 0 }, { x: 0, opacity: 1, duration: 0.5, delay: LEAVE * 0.7, stagger: 0.05, ease: "expo.out", clearProps: "transform,opacity" });
    },
    { dependencies: [step], scope: frame },
  );
  return (
    <div ref={frame} className={cn("relative overflow-clip", className)}>
      {panels.map(({ id, content }, index) => (
        <div
          key={id}
          inert={index !== step}
          className={cn(
            // On a phone the panel in view sets the height; where the window is tall and wide enough all fill the frame.
            "min-w-0 @2xl:tall:absolute @2xl:tall:inset-0 @2xl:tall:overflow-y-auto",
            index === step ? "relative" : "absolute inset-x-0 top-0",
            index !== 0 && "invisible",
          )}
        >
          {content}
        </div>
      ))}
    </div>
  );
}
