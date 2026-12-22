import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { Handjet } from "next/font/google";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";

import { fromInput } from "../draft";
import { useEditor, useSetting } from "../editor-context";
import { ServerIcon } from "../icon/server-icon";
import { selected } from "./dom";
import { MOTD_COLORS } from "./motd";
import { MotdLine } from "./motd-line";
import { MotdToolbar } from "./toolbar";
import { useMotd } from "./use-motd";

/** Pixel letters with Cyrillic that stay readable at any size, for this preview alone. */
const pixel = Handjet({ subsets: ["latin", "cyrillic"], weight: ["500", "800"] });

/** The entry is laid out at two screen pixels for one of the game's, then scaled to its place as a whole. */
const DOT = 2;
/** Text column, and the icon with the gap before it, in the game's pixels. */
const TEXT = 271;
const ICON = 36;
const LARGEST = 1.25;

/** The factor that fits the entry into its frame; narrow frames put the icon above the text. */
function useFit() {
  const frame = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const view = frame.current;
    if (!view) return;
    const measure = () => setWidth(view.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(view);
    return () => observer.disconnect();
  }, []);
  const stacked = width > 0 && width < 520;
  const size = (stacked ? TEXT : TEXT + ICON) * DOT;
  return { frame, width, stacked, size, scale: width > 0 ? Math.min(LARGEST, width / size) : 1 };
}

/** The server as its players see it in the multiplayer list, and the place to change its message and icon. */
export function ServerEntry() {
  const t = useTranslations("properties");
  const { server } = useEditor();
  const motd = useMotd();
  const [code, setCode] = useState(false);
  const slots = useSetting("max-players");
  const listed = useSetting("enable-status");
  const { frame, width, stacked, size, scale } = useFit();
  const { setting, lines, toolbar, tooLong } = motd;

  // The caret moves without an event of the field itself.
  const [first, second] = lines;
  useEffect(() => {
    const follow = () => {
      for (const line of [first, second]) {
        const at = line.root.current && document.activeElement === line.root.current && selected(line.root.current);
        if (at) line.onSelect(at);
      }
    };
    document.addEventListener("selectionchange", follow);
    return () => document.removeEventListener("selectionchange", follow);
  });

  const problem = tooLong.findIndex(Boolean);
  const online = listed.on || listed.absent;
  const status = (
    <span className="ml-auto flex shrink-0 items-center gap-2" style={{ color: MOTD_COLORS["7"] }}>
      {online && (
        <span>
          {server.players?.online ?? 0}
          <span style={{ color: MOTD_COLORS["8"] }}>/</span>
          {slots.value.trim() || slots.field.fallback}
        </span>
      )}
      <span className={cn("flex h-3.5 items-end gap-0.5", !online && "opacity-40")} aria-hidden="true">
        {[1, 2, 3, 4, 5].map((bar) => (
          <span key={bar} className="w-1" style={{ height: `${bar * 20}%`, backgroundColor: online ? MOTD_COLORS.a : MOTD_COLORS["8"] }} />
        ))}
      </span>
    </span>
  );
  const name = <span className="min-w-0 truncate text-white">{server.name}</span>;
  const text = (["first", "second"] as const).map((place, index) => (
    <MotdLine key={place} {...lines[index]} label={t("motd.line", { number: index + 1 })} placeholder={t(`motd.placeholders.${place}`)} />
  ));
  return (
    <div className="grid gap-3">
      <div data-no-drag className="server-entry rounded-xl border border-black/70 p-3 @xl:px-5 @xl:py-4">
        <div ref={frame}>
          <div style={{ height: (stacked ? 64 + 8 + 40 : 64) * scale }} className="overflow-visible">
            <div
              className={cn(pixel.className, "origin-top-left text-[23px] leading-[22px] font-medium tracking-[0.03em]", stacked ? "grid content-start gap-2" : "flex gap-2")}
              style={{ width: size, marginLeft: Math.max(0, (width - size * scale) / 2), transform: `scale(${scale})`, ["--line" as string]: "20px", ["--dot" as string]: `${DOT}px` }}
            >
              {stacked ? (
                <>
                  <div className="flex items-center gap-3">
                    <ServerIcon />
                    <div className="grid min-w-0 flex-1 gap-1 text-[30px] leading-[32px]">
                      {name}
                      <div className="flex">{status}</div>
                    </div>
                  </div>
                  <div>{text}</div>
                </>
              ) : (
                <>
                  <ServerIcon />
                  <div style={{ width: TEXT * DOT }} className="min-w-0">
                    <div className="flex items-center gap-3">
                      {name}
                      {status}
                    </div>
                    {text}
                  </div>
                </>
              )}
            </div>
          </div>
        </div>
      </div>
      {code ? (
        <div className="grid gap-2">
          <Textarea
            aria-label={t("motd.codeLabel")}
            rows={2}
            spellCheck={false}
            disabled={setting.locked}
            value={fromInput(setting.value)}
            onChange={(event) => setting.set(event.target.value)}
            className="min-h-0 resize-none font-mono"
          />
          <Button type="button" variant="outline" size="sm" className="justify-self-start" onClick={() => setCode(false)}>
            {t("motd.hideCode")}
          </Button>
        </div>
      ) : (
        <MotdToolbar {...toolbar} disabled={setting.locked} onCode={() => setCode(true)} />
      )}
      <p role={problem >= 0 ? "status" : undefined} className={cn("text-xs", problem >= 0 || motd.extra ? "text-warning" : "text-muted-foreground")}>
        {setting.locked ? setting.hint : problem >= 0 ? t("motd.tooLong", { number: problem + 1 }) : motd.extra ? t("motd.twoLines") : t("motd.tip")}
      </p>
    </div>
  );
}
