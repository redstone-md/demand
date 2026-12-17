import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

interface FormSectionProps {
  title: string;
  description?: string;
  icon?: LucideIcon;
  className?: string;
  children: ReactNode;
}

/** One category of a settings form: its title and meaning on the left, its fields on the right. */
export function FormSection({ title, description, icon: Icon, className, children }: FormSectionProps) {
  return (
    <section
      className={cn(
        "grid gap-x-10 gap-y-5 border-b py-6 first:pt-0 last:border-b-0 last:pb-0 md:grid-cols-[minmax(0,15rem)_minmax(0,1fr)]",
        className,
      )}
    >
      <header className="flex items-start gap-3">
        {Icon && (
          <span className="grid size-9 shrink-0 place-items-center rounded-lg border bg-muted/60" aria-hidden="true">
            <Icon className="size-4" />
          </span>
        )}
        <div className="min-w-0 space-y-1">
          <h2 className="text-sm font-semibold">{title}</h2>
          {description && <p className="text-sm leading-relaxed text-muted-foreground">{description}</p>}
        </div>
      </header>
      <div className="min-w-0">{children}</div>
    </section>
  );
}
