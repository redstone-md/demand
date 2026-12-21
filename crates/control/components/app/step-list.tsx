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

/** A card beside a form that explains what to do next or what to expect. */
export function StepList({ steps, title, numbered = true, className }: StepListProps) {
  const Heading = title ? "h3" : "h2";
  return (
    <aside className={cn("grid gap-5 rounded-2xl border bg-card p-5 @xl:p-6", className)}>
      {title && <h2 className="font-semibold">{title}</h2>}
      <ol className="grid gap-5">
        {steps.map((step, index) => (
          <li key={step.id} className="flex gap-3">
            <span
              className="grid size-8 shrink-0 place-items-center rounded-full border bg-muted/40 text-sm font-semibold tabular-nums"
              aria-hidden="true"
            >
              {numbered ? index + 1 : <step.icon className="size-4 text-muted-foreground" />}
            </span>
            <div className="min-w-0 space-y-1 pt-1">
              <Heading className="text-sm font-semibold">{step.title}</Heading>
              <p className="text-sm leading-relaxed text-muted-foreground">{step.text}</p>
            </div>
          </li>
        ))}
      </ol>
    </aside>
  );
}
