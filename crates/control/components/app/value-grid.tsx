import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

export interface GridValue {
  id: string;
  label: string;
  value: string;
  /** Extra marks after the label, such as a lock icon. */
  marks?: ReactNode;
}

/** Name and value pairs in bordered cells; values are monospace, empty ones show a dash. */
export function ValueGrid({ values, className }: { values: GridValue[]; className?: string }) {
  return (
    <dl className={cn("grid gap-3 @md:grid-cols-2", className)}>
      {values.map(({ id, label, value, marks }) => (
        <div key={id} className="min-w-0 rounded-lg border bg-muted/40 px-3 py-2">
          <dt className="flex items-center gap-1.5 text-xs text-muted-foreground">
            <span className="truncate">{label}</span>
            {marks}
          </dt>
          <dd className="truncate font-mono text-sm" title={value}>
            {value || "—"}
          </dd>
        </div>
      ))}
    </dl>
  );
}
