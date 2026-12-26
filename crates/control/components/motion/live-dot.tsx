import { cn } from "@/lib/utils";

interface LiveDotProps {
  /** Sends out a ring in the dot's colour, for what runs or changes. */
  pulse: boolean;
  /** The dot's background colour, and its size when not `size-2`. */
  className?: string;
}

/**
 * A status dot. The ring is an animated shadow, not a transform: Safari gives an endless transform a layer of its own,
 * and on a phone the banner around it could then stay unpainted, without its picture and name.
 */
export function LiveDot({ pulse, className }: LiveDotProps) {
  return <span aria-hidden="true" className={cn("inline-flex size-2 shrink-0 rounded-full", pulse && "live-dot", className)} />;
}
