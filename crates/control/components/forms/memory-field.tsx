import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { Input } from "@/components/ui/input";
import { Slider } from "@/components/ui/slider";
import { cn } from "@/lib/utils";

const GIB = 1024;
const STEP = 512;
/** Where the slider ends unless the value is higher; the number field takes the rest. */
const SLIDER_MAX = 24 * GIB;
const SIZES = [2, 4, 6, 8, 12, 16];

interface MemoryFieldProps {
  id: string;
  name: string;
  label: string;
  defaultValue?: string;
  min?: number;
  max?: number;
  invalid?: boolean;
  describedBy?: string;
}

/** Memory in MiB as a slider, common sizes and an exact number; the number is what the form sends. */
export function MemoryField({ id, name, label, defaultValue = "", min = STEP, max = SLIDER_MAX, invalid, describedBy }: MemoryFieldProps) {
  const t = useTranslations("servers.form");
  const [value, setValue] = useState(defaultValue);
  const input = useRef<HTMLInputElement>(null);
  const mb = Number(value) || 0;
  // Hints of the form follow its input events, which a value set from a script does not send.
  useEffect(() => {
    input.current?.dispatchEvent(new Event("change", { bubbles: true }));
  }, [value]);
  const top = Math.min(max, Math.max(SLIDER_MAX, mb));
  return (
    <div className="grid gap-3">
      <div className="flex items-center gap-4">
        <Slider
          value={[Math.min(top, Math.max(min, mb))]}
          min={Math.min(min, STEP)}
          max={top}
          step={STEP}
          onValueChange={([next]) => setValue(String(Math.max(min, next)))}
          aria-label={label}
          aria-valuetext={t("memoryValue", { gib: mb / GIB })}
        />
        <div className="relative w-32 shrink-0">
          <Input
            ref={input}
            id={id}
            name={name}
            type="number"
            required
            min={min}
            max={max}
            value={value}
            onChange={(event) => setValue(event.target.value)}
            aria-invalid={invalid || undefined}
            aria-describedby={describedBy}
            className="pr-11 text-right font-medium tabular-nums [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none"
          />
          <span className="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-xs text-muted-foreground">{t("mib")}</span>
        </div>
      </div>
      <div className="flex flex-wrap gap-1.5">
        {SIZES.filter((gib) => gib * GIB >= min && gib * GIB <= max).map((gib) => (
          <button
            key={gib}
            type="button"
            aria-pressed={mb === gib * GIB}
            onClick={() => setValue(String(gib * GIB))}
            className={cn(
              "rounded-full border px-3 py-1.5 text-xs font-medium tabular-nums transition-[background-color,border-color,color,scale] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 active:scale-95 motion-reduce:transition-none",
              mb === gib * GIB ? "border-primary bg-primary text-primary-foreground" : "bg-muted/40 text-muted-foreground hover:border-primary/50 hover:text-foreground",
            )}
          >
            {t("memoryValue", { gib })}
          </button>
        ))}
      </div>
    </div>
  );
}
