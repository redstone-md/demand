import { Check } from "lucide-react";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

export interface StepMark {
  id: string;
  label: string;
  /** Leads to a page of its own instead of a step of this form. */
  href?: string;
}

/** The steps of a form as a row of numbered marks on a line that fills up; finished ones can be reopened. */
export function Stepper({ label, steps, current, onPick }: { label: string; steps: StepMark[]; current: number; onPick?: (index: number) => void }) {
  return (
    <nav aria-label={label}>
      <ol className="flex items-center gap-2 @max-xs:gap-1 @2xl:gap-3">
        {steps.map((step, index) => {
          const done = index < current;
          const active = index === current;
          const mark = (
            <>
              <span
                className={cn(
                  "grid size-7 shrink-0 place-items-center rounded-full border text-xs font-semibold tabular-nums transition-[background-color,border-color,color,box-shadow] duration-300 motion-reduce:transition-none",
                  done && "border-primary bg-primary text-primary-foreground",
                  active && "border-primary bg-primary/20 text-foreground ring-4 ring-primary/20",
                  !done && !active && "bg-muted/40 text-muted-foreground",
                )}
              >
                {done ? <Check className="size-3.5" aria-hidden="true" /> : index + 1}
              </span>
              <span className={cn("text-sm whitespace-nowrap", active ? "font-semibold @max-md:sr-only" : "text-muted-foreground @max-3xl:sr-only")}>{step.label}</span>
            </>
          );
          const frame = "flex shrink-0 items-center gap-2 rounded-full outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50";
          return (
            <li key={step.id} aria-current={active ? "step" : undefined} className={cn("flex min-w-0 items-center gap-2 @max-xs:gap-1 @3xl:gap-2.5", index > 0 && "flex-auto")}>
              {index > 0 && (
                <span aria-hidden="true" className="h-0.5 min-w-1 flex-1 overflow-hidden rounded-full bg-border">
                  <span
                    className={cn(
                      "block h-full origin-left bg-primary transition-transform duration-500 ease-out motion-reduce:transition-none",
                      done || active ? "scale-x-100" : "scale-x-0",
                    )}
                  />
                </span>
              )}
              {step.href ? (
                <Link href={step.href} className={frame}>
                  {mark}
                </Link>
              ) : done && onPick ? (
                <button type="button" onClick={() => onPick(index)} className={frame}>
                  {mark}
                </button>
              ) : (
                <span className={frame}>{mark}</span>
              )}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
