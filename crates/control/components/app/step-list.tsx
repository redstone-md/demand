import type { LucideIcon } from "lucide-react";

import { cn } from "@/lib/utils";

export interface Step {
  id: string;
  icon: LucideIcon;
  title: string;
  text: string;
}

interface StepListProps {
  steps: Step[];
  title?: string;
  /** Numbers in the badges for steps to follow in order; icons for notes. */
  numbered?: boolean;
  className?: string;
}

/** Cards that explain what to do next or what to expect, beside a form. */
export function StepList({ steps, title, numbered = true, className }: StepListProps) {
  const Heading = title ? "h3" : "h2";
  return (
    <div className={cn("grid gap-3.5", className)}>
      {title && <h2 className="font-semibold">{title}</h2>}
      <ol className="grid gap-3.5">
        {steps.map((step, index) => (
          <li key={step.id} className="flex gap-3 rounded-2xl border bg-card p-5">
            <span
              className="flex size-8 shrink-0 items-center justify-center rounded-full border bg-muted/40 text-sm font-semibold tabular-nums"
              aria-hidden="true"
            >
              {numbered ? index + 1 : <step.icon className="size-4 text-muted-foreground" />}
            </span>
            <div className="min-w-0 space-y-1">
              <Heading className="flex items-center gap-2 font-semibold">
                {numbered && <step.icon className="size-4 text-muted-foreground" aria-hidden="true" />} {step.title}
              </Heading>
              <p className="text-sm leading-relaxed text-muted-foreground">{step.text}</p>
            </div>
          </li>
        ))}
      </ol>
    </div>
  );
}
