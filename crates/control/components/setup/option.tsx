import { Check, ChevronRight } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

interface OptionProps {
  icon: ReactNode;
  title: string;
  text: string;
  onClick: () => void;
  disabled?: boolean;
}

/** One way to go on, as a large row to press. */
export function Option({ icon, title, text, onClick, disabled }: OptionProps) {
  return (
    <button
      type="button"
      data-part=""
      onClick={onClick}
      disabled={disabled}
      className="group flex w-full items-center gap-4 rounded-2xl border bg-card p-4 text-left transition-[background-color,border-color,scale] outline-none hover:border-primary hover:bg-accent/40 focus-visible:ring-[3px] focus-visible:ring-ring/50 active:scale-[0.99] disabled:pointer-events-none disabled:opacity-60 motion-reduce:transition-none"
    >
      <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-primary/20 text-link [&_svg]:size-5">{icon}</span>
      <span className="min-w-0 flex-1">
        <span className="block font-medium">{title}</span>
        <span className="block text-sm leading-snug text-muted-foreground">{text}</span>
      </span>
      <ChevronRight className="size-5 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 motion-reduce:transition-none" aria-hidden="true" />
    </button>
  );
}

/** Something that is connected already. `waits` is for one that is on its way or away. */
export function Ready({ icon, title, text, waits = false }: { icon: ReactNode; title: string; text: string; waits?: boolean }) {
  return (
    <li data-part="" className="flex items-center gap-4 rounded-2xl border border-primary/50 bg-primary/10 p-4">
      <span className="grid size-11 shrink-0 place-items-center overflow-hidden rounded-xl [&>svg]:size-5">{icon}</span>
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium">{title}</span>
        <span className="block truncate text-sm text-muted-foreground">{text}</span>
      </span>
      <span className={cn("relative grid size-6 shrink-0 place-items-center rounded-full", waits ? "bg-warning/25" : "bg-primary text-primary-foreground")}>
        {waits ? <span className="size-2 animate-pulse rounded-full bg-warning motion-reduce:animate-none" /> : <Check className="size-3.5" aria-hidden="true" />}
      </span>
    </li>
  );
}
