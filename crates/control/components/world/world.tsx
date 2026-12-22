import { useEffect, useRef, useState } from "react";
import dynamic from "volt-rs/dynamic";

import { cn } from "@/lib/utils";

import type { WorldIsland } from "./types";

const WorldScene = dynamic(() => import("./scene"), { ssr: false });

/**
 * Floating voxel islands, one per server, over a sky that fades into the page. A decoration: whatever it shows must
 * also be on the page as text and links. The parent gives it its size, and three.js loads once it is about to be seen.
 */
export function World({ islands, className }: { islands: WorldIsland[]; className?: string }) {
  const frame = useRef<HTMLDivElement>(null);
  const [near, setNear] = useState(false);

  useEffect(() => {
    if (!frame.current) return;
    const sight = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return;
        setNear(true);
        sight.disconnect();
      },
      { rootMargin: "200px" },
    );
    sight.observe(frame.current);
    return () => sight.disconnect();
  }, []);

  return (
    <div ref={frame} aria-hidden className={cn("relative overflow-hidden", className)}>
      {near && <WorldScene islands={islands} />}
    </div>
  );
}
