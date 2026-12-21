import { cn } from "@/lib/utils";

export interface Choice {
  value: string;
  label: string;
  hint?: string;
}

interface ChoiceCardsProps {
  id: string;
  name: string;
  options: Choice[];
  defaultValue?: string;
  describedBy?: string;
}

/** A few options as radio cards; the first one carries `id`, so the field's label points at the group's start. */
export function ChoiceCards({ id, name, options, defaultValue, describedBy }: ChoiceCardsProps) {
  return (
    <div className="grid gap-2.5 @md:grid-cols-2" aria-describedby={describedBy}>
      {options.map((option, index) => (
        <label
          key={option.value}
          className={cn(
            "group relative flex min-w-0 cursor-pointer items-start gap-3 rounded-xl border bg-muted/30 p-4 transition-[background-color,border-color,scale] hover:border-primary/50 active:scale-[0.99] motion-reduce:transition-none",
            "has-checked:border-primary has-checked:bg-primary/10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50",
            index === 0 && options.length % 2 === 1 && "@md:col-span-2",
          )}
        >
          <input
            id={index === 0 ? id : undefined}
            type="radio"
            name={name}
            value={option.value}
            defaultChecked={option.value === defaultValue}
            className="peer sr-only"
          />
          <span
            aria-hidden="true"
            className="mt-0.5 grid size-4 shrink-0 place-items-center rounded-full border border-muted-foreground/50 peer-checked:border-primary peer-checked:bg-primary after:size-1.5 after:scale-0 after:rounded-full after:bg-primary-foreground after:transition-transform peer-checked:after:scale-100 motion-reduce:after:transition-none"
          />
          <span className="min-w-0">
            <span className="block truncate text-sm font-medium">{option.label}</span>
            {option.hint && <span className="mt-0.5 block text-xs leading-relaxed text-muted-foreground">{option.hint}</span>}
          </span>
        </label>
      ))}
    </div>
  );
}
