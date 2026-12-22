import { useEffect, useRef, type ReactNode } from "react";

import { presetBanner, type Preset } from "@/components/games/presets";
import { LiveBanner } from "@/components/scene/live-banner";
import type { SceneState } from "@/components/scene/types";
import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

export interface SceneLook {
  /** One of Demand's scenes, or the address of a game's own picture. */
  picture: Preset | (string & {});
  state: SceneState;
}

interface FrameProps {
  /** Names the page in view; its parts come in when it changes. */
  id: string;
  title: string;
  text?: string;
  header: ReactNode;
  scene: SceneLook;
  /** What stands in the scene. */
  stage: ReactNode;
  /** Buttons at the lower edge, within reach of a thumb. */
  footer?: ReactNode;
  children: ReactNode;
}

/** Each page brings its own frame, so the one before it is remembered here; only effects write it. */
let lastShown: string | undefined;

/** One idea of the setup: words and controls on one side, a living picture of what they change on the other. */
export function Frame({ id, title, text, header, scene, stage, footer, children }: FrameProps) {
  const page = useRef<HTMLDivElement>(null);
  const picture = scene.picture.includes("/") ? scene.picture : presetBanner(scene.picture as Preset);
  useGSAP(
    () => {
      if (!motionAllowed()) return;
      gsap.from("[data-part]", { y: 22, opacity: 0, duration: 0.55, stagger: 0.07, clearProps: "transform,opacity" });
      gsap.from("[data-stage]", { scale: 0.96, opacity: 0, duration: 0.7, delay: 0.1, clearProps: "transform,opacity" });
    },
    { scope: page, dependencies: [id] },
  );
  // A page that replaces another is announced, and Tab goes on from its top.
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (lastShown !== undefined && lastShown !== id) heading.current?.focus();
    lastShown = id;
  }, [id]);
  return (
    <div ref={page} className="@container/setup flex h-dvh flex-col overflow-hidden bg-background">
      {header}
      <div className="flex min-h-0 flex-1 flex-col gap-4 px-4 pb-4 @2xl/setup:px-6 @2xl/setup:pb-6 @4xl/setup:grid @4xl/setup:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)] @4xl/setup:gap-6">
        <div className="relative isolate h-36 shrink-0 overflow-hidden rounded-3xl border @2xl/setup:h-56 @4xl/setup:order-last @4xl/setup:h-auto">
          <LiveBanner src={picture} state={scene.state} className="absolute inset-0 -z-20" />
          <div aria-hidden="true" className="absolute inset-0 -z-10 bg-radial from-black/10 to-black/55" />
          <div key={id} data-stage="" className="grid h-full place-items-center p-4 @4xl/setup:p-10">
            {stage}
          </div>
        </div>
        <section className="flex min-h-0 flex-1 flex-col" aria-labelledby="setup-title">
          <div key={id} className="@container min-h-0 flex-1 overflow-y-auto overscroll-contain">
            <div className="mx-auto flex min-h-full w-full max-w-xl flex-col gap-5 px-1 py-2 @2xl/setup:justify-center @4xl/setup:gap-7 @4xl/setup:py-6">
              <div data-part="" className="grid gap-2">
                <h1 ref={heading} id="setup-title" tabIndex={-1} className="outline-none text-2xl leading-tight font-semibold tracking-tight text-balance @4xl/setup:text-4xl">
                  {title}
                </h1>
                {text && <p className="text-sm leading-relaxed text-muted-foreground text-pretty @4xl/setup:text-base">{text}</p>}
              </div>
              {children}
            </div>
          </div>
          {footer && <div className={cn("mx-auto flex w-full max-w-xl shrink-0 items-center gap-2 px-1 pt-3 pb-[env(safe-area-inset-bottom)]")}>{footer}</div>}
        </section>
      </div>
    </div>
  );
}
