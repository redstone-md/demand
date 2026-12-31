import { useEffect, useRef } from "react";

import { motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

import { BannerGl } from "./banner-gl";
import { layCanvas } from "./canvas";
import type { SceneState } from "./types";

interface LiveBannerProps {
  src: string;
  state: SceneState;
  className?: string;
  /** For the picture; its `object-position` also places the live one. */
  imageClassName?: string;
}

/** The plain picture in about the light of the scene, so the canvas does not turn day into night when it appears. */
const LIGHT: Record<SceneState, string> = {
  online: "",
  asleep: "brightness-[0.3] saturate-[0.6]",
  busy: "brightness-75 saturate-75",
  failed: "brightness-[0.45] saturate-50 sepia-[0.3]",
};

/**
 * A banner that breathes: depth under the pointer, night while the server sleeps, energy while it starts, daylight
 * while it runs. The plain picture lies under the canvas and is all there is without WebGL.
 */
export function LiveBanner({ src, state, className, imageClassName }: LiveBannerProps) {
  const image = useRef<HTMLImageElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const banner = useRef<BannerGl | null>(null);
  const latest = useRef(state);
  latest.current = state;

  useEffect(() => {
    if (!host.current) return;
    const canvas = layCanvas(host.current, "");
    // A copy asked for with permission to read its pixels; a host that refuses only costs the effect, not the picture.
    const picture = new Image();
    picture.crossOrigin = "anonymous";
    picture.onload = () => {
      if (!image.current) return;
      try {
        banner.current = new BannerGl(canvas, picture, image.current, !motionAllowed());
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
      canvas.remove();
    };
  }, [src]);

  useEffect(() => banner.current?.show(state), [state]);

  return (
    <div ref={host} aria-hidden className={cn("relative overflow-hidden", className)}>
      <img ref={image} src={src} alt="" className={cn("absolute inset-0 size-full object-cover", LIGHT[state], imageClassName)} />
    </div>
  );
}
