import { useState, type ComponentProps } from "react";

import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { cn } from "@/lib/utils";

/** Radix keeps the empty value for "nothing chosen", while lists here use it for choices such as "All games". */
const EMPTY = "__empty__";

type TriggerProps = Omit<ComponentProps<typeof SelectTrigger>, "value" | "defaultValue" | "name" | "onChange" | "children">;

interface OptionSelectProps extends TriggerProps {
  options: { value: string; label: string }[];
  /** With a value the parent keeps the choice; with `defaultValue` the select does. */
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  /** Sends the choice with the form under this name. */
  name?: string;
}

/** shadcn's select over a list of options. Like the browser's own, it takes the first one when the value is not among them. */
export function OptionSelect({ options, value, defaultValue, onValueChange, name, disabled, className, ...trigger }: OptionSelectProps) {
  const [own, setOwn] = useState(defaultValue);
  const wanted = value ?? own;
  const chosen = options.find((option) => option.value === wanted) ?? options[0];
  const choose = (next: string) => {
    const plain = next === EMPTY ? "" : next;
    setOwn(plain);
    onValueChange?.(plain);
  };
  return (
    <>
      {name && <input type="hidden" name={name} value={chosen?.value ?? ""} disabled={disabled} />}
      <Select value={chosen && (chosen.value || EMPTY)} onValueChange={choose} disabled={disabled}>
        <SelectTrigger {...trigger} className={cn("w-full min-w-0", className)}>
          {/* The label is given here, or the server would send an empty field. */}
          <SelectValue>{chosen?.label}</SelectValue>
        </SelectTrigger>
        <SelectContent position="popper" align="start">
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value || EMPTY}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </>
  );
}
