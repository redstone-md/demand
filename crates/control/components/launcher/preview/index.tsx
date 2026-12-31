import type { Backdrop, Look, Post } from "@volt/api";
import { useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

import { LOOK_VIEWS, LOOKS, type LookName } from "./looks";

export interface PreviewServer {
  id: string;
  name: string;
  backdrop: Backdrop;
}

interface LauncherPreviewProps {
  look: Look;
  news: Post[];
  servers: PreviewServer[];
  className?: string;
}

/** The launcher's home page in small, in each look a player can choose, painted as the owner edits it. */
export function LauncherPreview({ look, news, servers, className }: LauncherPreviewProps) {
  const t = useTranslations("launcher.studio.preview");
  const id = useId();
  const [shown, setShown] = useState<LookName>("panorama");
  const stage = useRef<HTMLDivElement>(null);
  const View = LOOK_VIEWS[shown];
  const listed = servers.length > 0 ? servers : [{ id: "sample", name: t("server"), backdrop: { scene: "forest" as const } }];
  const { background, border } = look.palette;

  useGSAP(
    () => {
      if (!motionAllowed()) return;
      gsap.from(stage.current, { autoAlpha: 0, duration: 0.35, ease: "power2.out", clearProps: "all" });
      gsap.from("[data-far]", { scale: 1.08, duration: 0.9, ease: "expo.out", clearProps: "scale" });
    },
    { scope: stage, dependencies: [shown] },
  );

  return (
    <figure data-reveal className={cn("grid min-w-0 content-start gap-3", className)}>
      <div className="@container aspect-[16/10] overflow-hidden rounded-2xl border" style={{ background, borderColor: border }} aria-hidden="true">
        <div ref={stage} className="relative flex size-full flex-col overflow-hidden text-white">
          <View look={look} news={news[0]} servers={listed} />
        </div>
      </div>
      <div role="radiogroup" aria-label={t("looks")} className="grid grid-cols-4 gap-1 rounded-xl border bg-card p-1">
        {LOOKS.map((name) => (
          <label
            key={name}
            className="grid h-9 min-w-0 cursor-pointer place-items-center rounded-lg px-1 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground has-checked:bg-accent has-checked:text-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50 @xl:text-sm"
          >
            <input type="radio" name={id} value={name} checked={shown === name} onChange={() => setShown(name)} className="sr-only" />
            <span className="max-w-full truncate">{t(`look.${name}`)}</span>
          </label>
        ))}
      </div>
      <figcaption className="text-xs text-muted-foreground">{t("caption")}</figcaption>
    </figure>
  );
}
