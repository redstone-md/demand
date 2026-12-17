import type { LucideIcon } from "lucide-react";

export interface Fact {
  /** Stable key; labels can repeat. */
  id: string;
  label: string;
  value: string;
  icon?: LucideIcon;
}

/** Short facts as a row of pills: icon, muted label, value. */
export function FactList({ facts }: { facts: Fact[] }) {
  return (
    <dl className="flex flex-wrap gap-2">
      {facts.map(({ id, icon: Icon, label, value }) => (
        <div key={id} className="flex min-w-0 items-center gap-1.5 rounded-full border bg-muted/40 px-3 py-1 text-xs">
          {Icon && <Icon className="size-3.5 text-muted-foreground" aria-hidden="true" />}
          <dt className="text-muted-foreground">{label}</dt>
          <dd className="max-w-48 truncate font-medium" title={value}>
            {value}
          </dd>
        </div>
      ))}
    </dl>
  );
}
