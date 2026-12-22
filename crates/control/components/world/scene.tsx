import { useEffect, useRef } from "react";
import { useRouter } from "volt-rs/navigation";

import { motionAllowed } from "@/lib/motion/gsap";

import { Engine } from "./engine";
import type { WorldIsland } from "./types";

/** The part of a world that needs three.js; `World` loads it once the page is up. */
export default function WorldScene({ islands }: { islands: WorldIsland[] }) {
  const host = useRef<HTMLDivElement>(null);
  const engine = useRef<Engine | null>(null);
  const labels = useRef(new Map<string, HTMLElement>());
  const router = useRouter();
  const open = useRef((href: string) => router.push(href));
  open.current = (href) => router.push(href);

  useEffect(() => {
    if (!host.current) return;
    try {
      engine.current = new Engine(
        host.current,
        {
          open: (href) => open.current(href),
          place: (id, x, y, shown) => {
            const label = labels.current.get(id);
            if (!label) return;
            label.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px) translate(-50%, 0)`;
            label.style.opacity = String(Math.max(0, shown * 3 - 2));
          },
        },
        !motionAllowed(),
      );
    } catch {
      // No WebGL here: the page keeps its background.
      return;
    }
    return () => {
      engine.current?.dispose();
      engine.current = null;
    };
  }, []);

  useEffect(() => engine.current?.update(islands), [islands]);

  return (
    <div ref={host} className="absolute inset-0 overflow-hidden">
      {islands.map(
        ({ id, name }) =>
          name && (
            <span
              key={id}
              ref={(label) => void (label ? labels.current.set(id, label) : labels.current.delete(id))}
              className="pointer-events-none absolute top-0 left-0 max-w-32 truncate rounded-full border bg-background/70 px-2 py-0.5 text-xs text-muted-foreground opacity-0"
            >
              {name}
            </span>
          ),
      )}
    </div>
  );
}
