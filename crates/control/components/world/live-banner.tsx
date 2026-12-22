import { useEffect, useRef } from "react";

import { motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

import { BannerGl } from "./banner-gl";
import type { WorldState } from "./types";

interface LiveBannerProps {
  src: string;
  state: WorldState;
  className?: string;
  /** For the picture; its `object-position` also places the live one. */
  imageClassName?: string;
}

/**
 * A banner that breathes: depth under the pointer, night while the server sleeps, energy while it starts, daylight
 * while it runs. The plain picture lies under the canvas and is all there is without WebGL.
 */
export function LiveBanner({ src, state, className, imageClassName }: LiveBannerProps) {
  const image = useRef<HTMLImageElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const banner = useRef<BannerGl | null>(null);
  const latest = useRef(state);
  latest.current = state;

  useEffect(() => {
    // A copy asked for with permission to read its pixels; a host that refuses only costs the effect, not the picture.
    const picture = new Image();
    picture.crossOrigin = "anonymous";
    picture.onload = () => {
      if (!canvas.current || !image.current) return;
      try {
        banner.current = new BannerGl(canvas.current, picture, image.current, !motionAllowed());
        banner.current.show(latest.current);
      } catch {
        // No WebGL: the plain picture stays.
      }
    };
    picture.src = src;
    return () => {
      picture.onload = null;
      banner.current?.dispose();
      banner.current = null;
    };
  }, [src]);

  useEffect(() => banner.current?.show(state), [state]);

  return (
    <div aria-hidden className={cn("relative overflow-hidden", className)}>
      <img ref={image} src={src} alt="" className={cn("absolute inset-0 size-full object-cover", imageClassName)} />
      {/* A lost context is never given back, so each picture gets a canvas of its own. */}
      <canvas key={src} ref={canvas} className="absolute inset-0 size-full opacity-0 transition-opacity duration-500 motion-reduce:transition-none" />
    </div>
  );
}
