import { memo } from "react";
import { useTranslations } from "use-intl";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

import { toSegments } from "./colour-codes";
import type { ConsoleEntry } from "./console-buffer";
import { clockTime, levelTone } from "./format";

const PILL = "inline-flex h-4.5 shrink-0 items-center rounded px-1.5 font-sans text-[10px] font-semibold tracking-wide";

const ADDRESS = /(https?:\/\/[^\s"'<>`]*[^\s"'<>`.,;:!?)\]}])/;

/** `text` with its web addresses as links, such as the one a game prints to sign its owner in. */
function Linked({ text }: { text: string }) {
  if (!ADDRESS.test(text)) return text;
  return text.split(ADDRESS).map((part, index) =>
    index % 2 ? (
      <a
        key={index}
        href={part}
        target="_blank"
        rel="noopener noreferrer nofollow"
        className="rounded-sm break-all text-link underline underline-offset-2 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
      >
        {part}
      </a>
    ) : (
      part
    ),
  );
}

/** A message with its ANSI and § styles, as React text: nothing is read as HTML. */
function Styled({ text }: { text: string }) {
  return (
    <>
      {toSegments(text).map((segment, index) => (
        <span
          key={index}
          style={segment.color ? { color: segment.color } : undefined}
          className={cn(
            segment.bold && "font-bold",
            segment.italic && "italic",
            segment.underline && "underline",
            segment.strike && "line-through",
            segment.underline && segment.strike && "[text-decoration-line:underline_line-through]",
          )}
        >
          <Linked text={segment.text} />
        </span>
      ))}
    </>
  );
}

function Time({ value }: { value: string }) {
  return <span className="shrink-0 text-console-foreground/65 tabular-nums">[{value}]</span>;
}

interface ConsoleRowProps {
  entry: ConsoleEntry;
  /** The sentence of a `system` entry. */
  sentence: string;
}

/** One console line: time, a level, command or panel pill, and the message. */
export const ConsoleRow = memo(function ConsoleRow({ entry, sentence }: ConsoleRowProps) {
  const t = useTranslations("servers.console");
  const row = "flex min-h-5 items-start gap-2 px-4 break-words whitespace-pre-wrap";
  if (entry.kind === "command") {
    return (
      <div className={row}>
        <Time value={clockTime(entry.at)} />
        <span className={cn(PILL, "mt-px bg-link/15 text-link")}>{t("cmd")}</span>
        <span className="min-w-0 flex-1 text-link">{entry.text}</span>
      </div>
    );
  }
  if (entry.kind === "system") {
    return (
      <div className={row}>
        <Time value={clockTime(entry.at)} />
        <Tooltip>
          <TooltipTrigger asChild>
            <span tabIndex={0} className={cn(PILL, "mt-px cursor-default bg-event text-console")}>
              {t("panel")}
            </span>
          </TooltipTrigger>
          <TooltipContent className="grid gap-0.5">
            {entry.actor && <span>{t("eventBy", { actor: entry.actor })}</span>}
            <span>{t("eventAt", { time: new Date(entry.at).toLocaleString() })}</span>
            {entry.plain && entry.event !== "idle" && <span>{entry.plain}</span>}
          </TooltipContent>
        </Tooltip>
        <span className="min-w-0 flex-1 font-sans text-event">{sentence}</span>
      </div>
    );
  }
  const { time, level, message } = entry.parsed;
  if (!time && !level) {
    return (
      <div className={cn(row, "text-console-foreground/90")}>
        <span className="min-w-0 flex-1">{message ? <Styled text={message} /> : " "}</span>
      </div>
    );
  }
  return (
    <div className={cn(row, "text-console-foreground/90")}>
      {time && <Time value={time} />}
      {level && <span className={cn(PILL, "mt-px min-w-11 justify-center", levelTone(level))}>{level}</span>}
      <span className="min-w-0 flex-1">
        <Styled text={message} />
      </span>
    </div>
  );
});
