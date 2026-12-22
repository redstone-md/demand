import { useEffect, useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { useDrag } from "@/lib/gestures/use-drag";
import { gsap } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

/** How far the page must come down to be reloaded, and where it waits meanwhile. */
const TRIGGER = 72;
const REST = 56;

/** The browser has its own pull to refresh; the installed app has none, or one that restarts it. */
const installed = () => window.matchMedia("(display-mode: standalone)").matches && window.matchMedia("(pointer: coarse)").matches;

/** Pulling the page down at its top reloads its data, in the installed app on a phone. */
export function PullToRefresh({ children }: { children: ReactNode }) {
  const t = useTranslations("common");
  const router = useRouter();
  const [on, setOn] = useState(false);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const page = useRef<HTMLDivElement>(null);
  const mark = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!installed()) return;
    setOn(true);
    document.documentElement.style.overscrollBehaviorY = "none";
    return () => {
      document.documentElement.style.overscrollBehaviorY = "";
    };
  }, []);

  const place = (y: number, duration = 0) => {
    // No transform is left behind: it would unstick what sticks inside.
    gsap.to(page.current, { y, duration, overwrite: true, clearProps: y === 0 ? "transform" : "" });
    gsap.to(mark.current, { y: y - REST, autoAlpha: Math.min(1, y / REST), rotate: y * 2, duration, overwrite: true });
  };
  useDrag(
    page,
    {
      axis: "y",
      can: (way) => way === 1 && !busy && window.scrollY <= 0,
      onMove: (delta) => {
        const y = Math.max(0, delta) * 0.5;
        setReady(y >= TRIGGER);
        place(y);
      },
      onEnd: async (delta) => {
        setReady(false);
        if (delta * 0.5 < TRIGGER) return place(0, 0.35);
        setBusy(true);
        place(REST, 0.25);
        try {
          await router.refresh();
        } finally {
          setBusy(false);
          place(0, 0.4);
        }
      },
    },
    on,
  );
  return (
    <div className="relative h-full">
      {on && (
        <div ref={mark} className="invisible absolute inset-x-0 top-0 flex h-14 items-center justify-center">
          <span role="status" className={cn("grid size-10 place-items-center rounded-full border bg-card text-muted-foreground transition-colors", (ready || busy) && "text-link")}>
            <CubeSpinner className="size-5 text-[1.25rem]" />
            {busy && <span className="sr-only">{t("loading")}</span>}
          </span>
        </div>
      )}
      <div ref={page} className="h-full">
        {children}
      </div>
    </div>
  );
}
