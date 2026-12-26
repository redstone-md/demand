import { Eye, EyeOff } from "lucide-react";
import { useState, type ComponentProps } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Slider } from "@/components/ui/slider";
import { Switch } from "@/components/ui/switch";

interface SwitchInputProps {
  id: string;
  name: string;
  /** What the form sends when it is on and when it is off. */
  values: { on: string; off: string };
  defaultValue?: string;
  disabled?: boolean;
  describedBy?: string;
}

const MEANS_ON = ["1", "true", "yes", "on", "enabled"];

/** Whether `value` stands for on: servers made before the switch can have the other spelling of it. */
const isOn = (value: string, on: string) => value === on || (MEANS_ON.includes(on.toLowerCase()) && MEANS_ON.includes(value.toLowerCase()));

/** A switch that always sends a value, unlike a checkbox. */
export function SwitchInput({ id, name, values, defaultValue = "", disabled, describedBy }: SwitchInputProps) {
  const [on, setOn] = useState(isOn(defaultValue, values.on));
  return (
    <>
      <input type="hidden" name={name} value={on ? values.on : values.off} disabled={disabled} />
      <Switch id={id} checked={on} onCheckedChange={setOn} disabled={disabled} aria-describedby={describedBy} />
    </>
  );
}

/** A password that is hidden until asked for; it keeps the value it has. */
export function SecretInput(props: Omit<ComponentProps<typeof Input>, "type">) {
  const t = useTranslations("common.secret");
  const [shown, setShown] = useState(false);
  const Icon = shown ? EyeOff : Eye;
  return (
    <div className="relative">
      <Input {...props} type={shown ? "text" : "password"} className="pr-10" />
      <Button type="button" variant="ghost" size="icon" className="absolute inset-y-0 right-0 text-muted-foreground" aria-label={t(shown ? "hide" : "show")} onClick={() => setShown(!shown)}>
        <Icon />
      </Button>
    </div>
  );
}

/** The most values a slider can have and still be set with a finger. */
const MAX_STOPS = 200;

/** Whether a number between these bounds gets a slider beside its field. */
export const slides = (min?: number, max?: number, step?: number | "any") => min !== undefined && max !== undefined && max > min && (step === "any" ? max - min <= MAX_STOPS / 10 : max - min <= MAX_STOPS);

type RangeInputProps = Omit<ComponentProps<typeof Input>, "type" | "min" | "max" | "defaultValue"> & { label: string; min: number; max: number; defaultValue?: string };

/** A number with few values: a slider, and a field for the exact one, which the form sends. */
export function RangeInput({ label, min, max, step, defaultValue = "", disabled, ...input }: RangeInputProps) {
  const [value, setValue] = useState(defaultValue);
  const number = Number(value);
  return (
    <div className="flex items-center gap-4">
      <Slider
        value={[Math.min(max, Math.max(min, Number.isFinite(number) ? number : min))]}
        min={min}
        max={max}
        step={step === "any" ? 0.1 : 1}
        disabled={disabled}
        onValueChange={([next]) => setValue(String(Math.round(next * 10) / 10))}
        aria-label={label}
      />
      <Input
        {...input}
        type="number"
        min={min}
        max={max}
        step={step}
        disabled={disabled}
        value={value}
        onChange={(event) => setValue(event.target.value)}
        className="w-20 shrink-0 text-center font-medium tabular-nums [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none"
      />
    </div>
  );
}
