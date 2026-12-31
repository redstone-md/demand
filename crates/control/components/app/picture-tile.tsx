import { Check } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

interface PictureTileProps {
  label: string;
  active: boolean;
  disabled?: boolean;
  /** The shape of the picture. */
  className?: string;
  onPick: () => void;
  children: ReactNode;
}

/** One picture of several to choose from, as a list item: a click takes it at once. */
export function PictureTile({ label, active, disabled, className, onPick, children }: PictureTileProps) {
  return (
    <li className="min-w-0">
      <button
        type="button"
        aria-pressed={active}
        disabled={disabled}
        onClick={onPick}
        className="group grid w-full gap-1.5 text-left text-xs font-medium focus-visible:outline-none disabled:opacity-60"
      >
        <span
          className={cn(
            "relative block overflow-hidden rounded-xl border bg-muted ring-offset-2 ring-offset-background transition-shadow group-hover:ring-2 group-hover:ring-border group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
            className,
            active && "ring-2 ring-link group-hover:ring-link",
          )}
        >
          {children}
          {active && (
            <span className="absolute top-1.5 right-1.5 grid size-5 place-items-center rounded-full bg-primary text-primary-foreground">
              <Check className="size-3" aria-hidden="true" />
            </span>
          )}
        </span>
        <span className="truncate text-muted-foreground group-aria-pressed:text-foreground">{label}</span>
      </button>
    </li>
  );
}
