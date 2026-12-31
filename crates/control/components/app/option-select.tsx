import { useRef, useState, type ComponentProps } from "react";

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { cn } from "@/lib/utils";

type TriggerProps = Omit<ComponentProps<typeof SelectTrigger>, "value" | "defaultValue" | "name" | "onChange" | "children">;

interface OptionSelectProps extends TriggerProps {
  options: { value: string; label: string }[];
  /** With a value the parent keeps the choice; with `defaultValue` the select does. */
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  /** Sends the choice with the form under this name. */
  name?: string;
  /** With a name: the form is not sent while the empty value is chosen. */
  required?: boolean;
}

/**
 * shadcn's select over a list of options. Like the browser's own, it takes the first one when the value is not among
 * them. Radix knows the options by their place in the list: it keeps the empty value for "nothing chosen", while lists
 * here use it for choices such as "All games".
 */
export function OptionSelect({ options, value, defaultValue, onValueChange, name, required, disabled, className, ...trigger }: OptionSelectProps) {
  const [own, setOwn] = useState(defaultValue);
  const row = useRef<HTMLDivElement>(null);
  const at = Math.max(0, options.findIndex((option) => option.value === (value ?? own)));
  const chosen = options[at];
  const choose = (place: string) => {
    const next = options[Number(place)].value;
    setOwn(next);
    onValueChange?.(next);
  };
  return (
    <div ref={row} className="relative w-full min-w-0">
      {name && (
        // Not a hidden input: the browser checks `required` on it, says so here and moves the reader on to the select.
        <input
          name={name}
          value={chosen?.value ?? ""}
          required={required}
          disabled={disabled}
          tabIndex={-1}
          aria-hidden
          onChange={() => undefined}
          onFocus={() => row.current?.querySelector("button")?.focus()}
          className="pointer-events-none absolute inset-0 -z-10 size-full opacity-0"
        />
      )}
      <Select value={chosen && String(at)} onValueChange={choose} disabled={disabled} required={required}>
        <SelectTrigger {...trigger} className={cn("w-full min-w-0", className)}>
          {/* The label is given here, or the server would send an empty field. */}
          <SelectValue>{chosen?.label}</SelectValue>
        </SelectTrigger>
        <SelectContent position="popper" align="start">
          {options.map((option, index) => (
            <SelectItem key={option.value} value={String(index)}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
