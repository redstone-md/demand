import { useEffect, useRef } from "react";

import { motionAllowed } from "@/lib/motion/gsap";

import { Engine } from "./engine";
import type { WorldIsland } from "./types";

/** The part of a world that needs three.js; `World` loads it once the page is up. */
export default function WorldScene({ islands }: { islands: WorldIsland[] }) {
  const host = useRef<HTMLDivElement>(null);
  const engine = useRef<Engine | null>(null);

  useEffect(() => {
    if (!host.current) return;
    try {
      engine.current = new Engine(host.current, !motionAllowed());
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

  return <div ref={host} className="absolute inset-0 overflow-hidden" />;
}
