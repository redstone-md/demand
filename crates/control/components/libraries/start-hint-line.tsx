import { TriangleAlert } from "lucide-react";

import { CubeSpinner } from "@/components/motion/cube-loader";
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
      {hint.tone === "busy" && <CubeSpinner className="mt-1 shrink-0" />}
      {hint.tone === "danger" && <TriangleAlert className="mt-1 size-3.5 shrink-0" aria-hidden="true" />}
      <span className="min-w-0">{hint.text}</span>
    </p>
  );
}
