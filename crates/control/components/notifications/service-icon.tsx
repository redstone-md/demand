import type { ChannelKind } from "@volt/api";
import { siDiscord, siTelegram } from "simple-icons";

import { cn } from "@/lib/utils";

const GLYPHS = { telegram: siTelegram, discord: siDiscord };

/** The logo of a messenger. */
export function ServiceIcon({ kind, className }: { kind: ChannelKind; className?: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className={cn("size-4 shrink-0", className)}>
      <path d={GLYPHS[kind].path} />
    </svg>
  );
}
