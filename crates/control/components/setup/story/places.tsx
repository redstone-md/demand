import { Cloud, Home, Save, Server, type LucideIcon } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslations } from "use-intl";

import { gsap, motionAllowed } from "@/lib/motion/gsap";
import { presetIcon } from "@/components/games/presets";
import { cn } from "@/lib/utils";

import type { Place } from "./beats";

const PLACES: { id: Place; icon: LucideIcon }[] = [
  { id: "vault", icon: Save },
  { id: "home", icon: Home },
  { id: "rented", icon: Server },
  { id: "cloud", icon: Cloud },
];

/** Where the server can be; its block hops from the saved worlds to a machine and back. */
export function Places({ at, awake }: { at: Place; awake: boolean }) {
  const t = useTranslations("setup.story.places");
  const row = useRef<HTMLUListElement>(null);
  const block = useRef<HTMLImageElement>(null);
  const place = useRef(at);

  useEffect(() => {
    const host = row.current;
    const cube = block.current;
    if (!host || !cube) return;
    const spot = () => {
      const slot = host.querySelector<HTMLElement>(`[data-place=${at}] [data-slot]`)!.getBoundingClientRect();
      const base = host.getBoundingClientRect();
      return { x: slot.left - base.left + slot.width / 2 - cube.offsetWidth / 2, y: slot.top - base.top + slot.height / 2 - cube.offsetHeight / 2 };
    };
    const to = spot();
    const moved = place.current !== at;
    place.current = at;
    if (moved && motionAllowed()) {
      gsap.to(cube, { x: to.x, duration: 0.9, ease: "power2.inOut" });
      gsap.to(cube, { keyframes: { y: [Number(gsap.getProperty(cube, "y")), to.y - 56, to.y] }, duration: 0.9, ease: "power1.inOut" });
      gsap.fromTo(cube, { rotation: 0 }, { rotation: at === "vault" ? -8 : 8, duration: 0.45, yoyo: true, repeat: 1, ease: "sine.inOut" });
    } else {
      gsap.set(cube, { ...to, autoAlpha: 1 });
    }
    const observer = new ResizeObserver(() => {
      if (!gsap.isTweening(cube)) gsap.set(cube, { ...spot(), autoAlpha: 1 });
    });
    observer.observe(host);
    return () => observer.disconnect();
  }, [at]);

  return (
    <ul ref={row} aria-hidden="true" className="relative grid grid-cols-4 gap-2 @2xl/story:gap-3">
      {PLACES.map(({ id, icon: Icon }) => (
        <li
          key={id}
          data-place={id}
          className={cn(
            "grid justify-items-center gap-2 rounded-2xl border border-white/10 bg-black/45 px-1.5 pt-3 pb-2.5 text-white/70 backdrop-blur-md transition-[background-color,border-color,color] duration-500",
            id === at && "border-ring/70 bg-black/60 text-white",
          )}
        >
          <span data-slot="" className={cn("grid size-14 place-items-center rounded-xl border border-dashed border-white/20 @2xl/story:size-20", id === at && "border-solid border-ring/50")}>
            <Icon className={cn("size-5 opacity-60 transition-opacity @2xl/story:size-6", id === at && "opacity-0")} />
          </span>
          <span className="w-full truncate text-center text-[0.6875rem] font-medium @2xl/story:text-xs">{t(id)}</span>
        </li>
      ))}
      <img
        ref={block}
        src={presetIcon("ocean")}
        alt=""
        className={cn("pointer-events-none invisible absolute top-0 left-0 size-14 object-contain drop-shadow-lg transition-[filter] duration-700 @2xl/story:size-20", !awake && "brightness-60 saturate-50")}
      />
    </ul>
  );
}
