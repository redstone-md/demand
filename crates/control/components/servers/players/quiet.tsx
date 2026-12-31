import { Moon } from "lucide-react";
import type { ReactNode } from "react";

/** Why a tile has nothing to show, in the middle of it. */
export function Quiet({ children }: { children: ReactNode }) {
  return (
    <div className="grid flex-1 place-content-center justify-items-center gap-3 py-8 text-center">
      <span className="grid size-12 place-items-center rounded-2xl bg-muted text-muted-foreground">
        <Moon className="size-5" aria-hidden="true" />
      </span>
      <p className="max-w-xs text-sm leading-relaxed text-muted-foreground">{children}</p>
    </div>
  );
}
