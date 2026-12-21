import { Loader2, TriangleAlert } from "lucide-react";

import type { StartHint } from "@/components/libraries/use-start-hint";
import { cn } from "@/lib/utils";

/** The hint beside a Start button, with a spinner while a swap runs. */
export function StartHintLine({ hint, className }: { hint: StartHint; className?: string }) {
  return (
    <p
      role={hint.tone === "danger" ? "alert" : "status"}
      className={cn(
        "flex min-w-0 items-start gap-2 text-sm leading-relaxed",
        hint.tone === "danger" ? "text-danger" : hint.tone === "busy" ? "text-foreground" : "text-muted-foreground",
        className,
      )}
    >
      {hint.tone === "busy" && <Loader2 className="mt-1 size-3.5 shrink-0 animate-spin motion-reduce:animate-none" aria-hidden="true" />}
      {hint.tone === "danger" && <TriangleAlert className="mt-1 size-3.5 shrink-0" aria-hidden="true" />}
      <span className="min-w-0">{hint.text}</span>
    </p>
  );
}
