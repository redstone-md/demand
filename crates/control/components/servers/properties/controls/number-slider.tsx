import type { ReactNode } from "react";

import { Input } from "@/components/ui/input";
import { Slider } from "@/components/ui/slider";
import { cn } from "@/lib/utils";

import { useSetting } from "../editor-context";
import { SettingHint, SettingName } from "./label";

interface NumberSliderProps {
  name: string;
  /** The values the slider stops at, from low to high; the field beside it takes any other. */
  stops: readonly number[];
  /** What a value means, such as "10 minutes". */
  format?: (value: number) => string;
  warning?: string;
  children?: ReactNode;
  className?: string;
}

export const range = (from: number, to: number, step = 1) => Array.from({ length: Math.floor((to - from) / step) + 1 }, (_, index) => from + index * step);

/** The stop nearest to a value the slider does not have. */
const nearest = (stops: readonly number[], value: number) =>
  stops.reduce((best, stop, index) => (Math.abs(stop - value) < Math.abs(stops[best] - value) ? index : best), 0);

/** A number as a slider over its useful values, with a field for an exact one. */
export function NumberSlider({ name, stops, format, warning, children, className }: NumberSliderProps) {
  const setting = useSetting(name);
  const { id, value, number, locked, absent, error, label, set } = setting;
  if (absent) return null;
  const meaning = format?.(number);
  return (
    <div className={cn("grid min-w-0 content-start gap-1", className)}>
      <div className="flex min-h-8 items-center justify-between gap-3">
        <label htmlFor={id} className="min-w-0">
          <SettingName setting={setting} />
        </label>
        <span className="flex shrink-0 items-center gap-2">
          {meaning && meaning !== value && <span className="text-xs text-muted-foreground tabular-nums">{meaning}</span>}
          <NumberInput id={id} value={value} disabled={locked} invalid={error !== undefined} onChange={set} />
        </span>
      </div>
      <Slider
        aria-label={label}
        aria-valuetext={meaning ?? String(number)}
        min={0}
        max={stops.length - 1}
        value={[nearest(stops, number)]}
        disabled={locked}
        onValueChange={([index]) => set(stops[index])}
      />
      <SettingHint setting={setting} warning={warning}>
        {children}
      </SettingHint>
    </div>
  );
}

interface NumberInputProps {
  id: string;
  value: string;
  disabled: boolean;
  invalid: boolean;
  onChange: (value: string) => void;
  className?: string;
}

/** A short number field that grows with what is typed. */
export function NumberInput({ id, value, disabled, invalid, onChange, className }: NumberInputProps) {
  return (
    <Input
      id={id}
      inputMode="numeric"
      autoComplete="off"
      value={value}
      disabled={disabled}
      aria-invalid={invalid || undefined}
      aria-describedby={`${id}-hint`}
      onChange={(event) => onChange(event.target.value)}
      style={{ width: `calc(${Math.max(2, value.length)}ch + 1.75rem)` }}
      className={cn("h-8 px-3 text-center font-medium tabular-nums", className)}
    />
  );
}
