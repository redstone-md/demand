import { cn } from "@/lib/utils";

/** A small square standing in for a player's skin head: the name's first letter on a hue taken from the
 * name, so it needs no request to a skin service. Geyser's dot before Bedrock names is skipped. */
export function PlayerHead({ name, className }: { name: string; className?: string }) {
  let hash = 0;
  for (const char of name) hash = (hash * 31 + char.charCodeAt(0)) % 360;
  return (
    <span
      aria-hidden="true"
      style={{ backgroundColor: `hsl(${hash} 45% 38%)` }}
      className={cn("inline-flex size-4 shrink-0 items-center justify-center rounded-[3px] font-sans text-[10px] font-bold text-console-foreground uppercase", className)}
    >
      {name.replace(/^\./, "").charAt(0)}
    </span>
  );
}
