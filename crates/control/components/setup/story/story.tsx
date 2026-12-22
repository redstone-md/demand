import { ArrowRight, Pause, Play } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { presetBanner } from "@/components/games/presets";
import { LiveBanner } from "@/components/scene/live-banner";
import { Button } from "@/components/ui/button";
import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";

import { TopBar } from "../top-bar";
import { BEAT_SECONDS, BEATS } from "./beats";
import { Places } from "./places";
import { Plate } from "./plate";

interface StoryProps {
  /** What the main button says, and where it leads. */
  action: string;
  onDone: () => void;
}

/** How Demand works, told by one server that wakes, plays, saves itself and moves. Runs by itself, and can be
 * paused, skipped or stepped through; with reduced motion it waits for the reader. */
export function Story({ action, onDone }: StoryProps) {
  const t = useTranslations("setup.story");
  const [at, setAt] = useState(0);
  const [running, setRunning] = useState(false);
  const words = useRef<HTMLDivElement>(null);
  const bars = useRef<HTMLOListElement>(null);
  const beat = BEATS[at];
  useEffect(() => setRunning(motionAllowed()), []);

  useGSAP(
    () => {
      const fills = gsap.utils.toArray<HTMLElement>("[data-fill]", bars.current);
      fills.forEach((fill, index) => gsap.set(fill, { scaleX: index < at || (index === at && !running) ? 1 : 0 }));
      if (!running) return;
      gsap.to(fills[at], {
        scaleX: 1,
        duration: BEAT_SECONDS,
        ease: "none",
        onComplete: () => (at < BEATS.length - 1 ? setAt(at + 1) : setRunning(false)),
      });
    },
    { dependencies: [at, running], revertOnUpdate: true },
  );
  useGSAP(
    () => {
      if (motionAllowed()) gsap.from(words.current!.children, { y: 18, opacity: 0, duration: 0.6, stagger: 0.08 });
    },
    { dependencies: [at] },
  );
  const jump = (index: number) => {
    setRunning(false);
    setAt(index);
  };

  return (
    <section aria-label={t("label")} className="@container/story relative isolate flex h-dvh flex-col overflow-hidden bg-black text-white">
      <LiveBanner src={presetBanner("ocean")} state={beat.scene} className="absolute inset-0 -z-20" />
      <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-black/90 via-black/35 to-black/45 @4xl/story:bg-linear-to-tr @4xl/story:from-black/90 @4xl/story:via-black/30 @4xl/story:to-black/40" />
      <div className="@container/setup">
        <TopBar />
      </div>
      <div className="mx-auto grid min-h-0 w-full max-w-7xl flex-1 content-end gap-6 p-5 pb-[calc(1.5rem+env(safe-area-inset-bottom))] @2xl/story:p-10 @4xl/story:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] @4xl/story:items-end @4xl/story:gap-14">
        <div className="grid gap-3 self-end @4xl/story:order-last">
          <Plate beat={beat} />
          <Places at={beat.place} awake={beat.scene !== "asleep"} />
        </div>
        <div className="grid gap-6">
          <div ref={words} aria-live="polite" className="grid min-h-36 content-end gap-3 @2xl/story:min-h-48">
            <h1 className="text-3xl leading-tight font-semibold tracking-tight text-balance @2xl/story:text-5xl">{t(`beats.${beat.key}.title`)}</h1>
            <p className="max-w-xl text-base leading-relaxed text-white/80 text-pretty @2xl/story:text-lg">{t(`beats.${beat.key}.text`)}</p>
          </div>
          <div className="flex items-center gap-3">
            <ol ref={bars} className="flex flex-1 gap-1.5">
              {BEATS.map(({ key }, index) => (
                <li key={key} className="flex-1">
                  <button
                    type="button"
                    onClick={() => jump(index)}
                    aria-current={index === at ? "step" : undefined}
                    aria-label={t("beat", { number: index + 1, title: t(`beats.${key}.title`) })}
                    className="group block w-full rounded-full py-3 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/60"
                  >
                    <span className="block h-1 overflow-hidden rounded-full bg-white/25 transition-colors group-hover:bg-white/40">
                      <span data-fill="" className="block h-full origin-left scale-x-0 rounded-full bg-white" />
                    </span>
                  </button>
                </li>
              ))}
            </ol>
            <button
              type="button"
              onClick={() => (!running && at === BEATS.length - 1 ? (setAt(0), setRunning(true)) : setRunning(!running))}
              aria-label={running ? t("pause") : t("play")}
              className="grid size-9 shrink-0 place-items-center rounded-full border border-white/20 bg-black/30 outline-none hover:bg-black/60 focus-visible:ring-[3px] focus-visible:ring-ring/60"
            >
              {running ? <Pause className="size-4" /> : <Play className="size-4" />}
            </button>
          </div>
          <Button size="lg" onClick={onDone} className="h-12 w-full text-base @2xl/story:w-auto @2xl/story:justify-self-start @2xl/story:px-8">
            {action} <ArrowRight />
          </Button>
        </div>
      </div>
    </section>
  );
}
