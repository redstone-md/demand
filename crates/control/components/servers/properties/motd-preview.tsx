import { Pickaxe } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { motdLines, MOTD_COLORS, scramble, type MotdSpan } from "./motd";

interface MotdPreviewProps {
  name: string;
  motd: string;
  maxPlayers: string;
  /** `server-icon.png` as a data URL. */
  icon?: string;
}

/** Re-rolls obfuscated text the way the client does, unless the visitor asked for less motion. */
function useScrambleTick(active: boolean) {
  const [tick, setTick] = useState(0);
  useEffect(() => {
    if (!active || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const timer = setInterval(() => setTick((value) => value + 1), 120);
    return () => clearInterval(timer);
  }, [active]);
  return tick;
}

function Span({ span, tick }: { span: MotdSpan; tick: number }) {
  const decoration = [span.underline && "underline", span.strike && "line-through"].filter(Boolean).join(" ");
  return (
    <span
      style={{
        color: span.color,
        fontWeight: span.bold ? 700 : undefined,
        fontStyle: span.italic ? "italic" : undefined,
        textDecorationLine: decoration || undefined,
      }}
    >
      {span.obfuscated ? scramble(span.text, tick) : span.text}
    </span>
  );
}

/** The server as the multiplayer list shows it: icon, name, players, signal and the two MOTD lines. */
export function MotdPreview({ name, motd, maxPlayers, icon }: MotdPreviewProps) {
  const t = useTranslations("properties.motd");
  const { lines, extra } = motdLines(motd);
  const tick = useScrambleTick(lines.some((line) => line.some((span) => span.obfuscated)));
  const slots = maxPlayers.trim() || "20";
  return (
    <figure className="grid gap-2">
      <div
        aria-label={t("preview")}
        role="img"
        className="flex gap-2 overflow-hidden rounded-md border border-black/60 p-1.5 font-mono text-sm leading-5 shadow-inner"
        style={{
          // The dark dirt texture of the server list, drawn with gradients instead of a game asset.
          backgroundColor: "#211a14",
          backgroundImage:
            "repeating-linear-gradient(45deg, rgb(255 255 255 / 0.025) 0 4px, transparent 4px 8px), repeating-linear-gradient(-45deg, rgb(0 0 0 / 0.25) 0 4px, transparent 4px 8px)",
        }}
      >
        {icon ? (
          <img src={icon} alt="" width={64} height={64} className="size-16 shrink-0 [image-rendering:pixelated]" />
        ) : (
          <span className="grid size-16 shrink-0 place-items-center bg-black/40 text-white/50" aria-hidden="true">
            <Pickaxe className="size-7" />
          </span>
        )}
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="min-w-0 flex-1 truncate text-white">{name}</span>
            <span style={{ color: MOTD_COLORS["7"] }}>0/{slots}</span>
            <span className="flex h-3.5 items-end gap-px" aria-hidden="true">
              {[1, 2, 3, 4, 5].map((bar) => (
                <span key={bar} className="w-0.5" style={{ height: `${bar * 20}%`, backgroundColor: MOTD_COLORS.a }} />
              ))}
            </span>
          </div>
          {lines.map((line, index) => (
            <p key={index} className="min-h-5 truncate whitespace-pre">
              {line.map((span, spanIndex) => (
                <Span key={spanIndex} span={span} tick={tick} />
              ))}
            </p>
          ))}
        </div>
      </div>
      {extra && <figcaption className="text-xs text-muted-foreground">{t("twoLines")}</figcaption>}
    </figure>
  );
}
