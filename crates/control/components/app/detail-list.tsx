import type { ReactNode } from "react";

export interface Detail {
  id: string;
  label: string;
  value: ReactNode;
}

/** Name and value rows split by hairlines; empty values show a dash. */
export function DetailList({ details }: { details: Detail[] }) {
  return (
    <dl className="divide-y text-sm">
      {details.map(({ id, label, value }) => (
        <div key={id} className="flex min-w-0 items-center justify-between gap-4 py-2.5 first:pt-0 last:pb-0">
          <dt className="shrink-0 text-muted-foreground">{label}</dt>
          <dd className="flex min-w-0 items-center justify-end gap-2 text-right font-medium break-words">{value || "—"}</dd>
        </div>
      ))}
    </dl>
  );
}
