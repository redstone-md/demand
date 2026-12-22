import { Eye, EyeOff } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";

import { fromInput, toInput } from "../draft";
import { useSetting } from "../editor-context";
import { NumberInput } from "./number-slider";
import { SettingHint, SettingName } from "./label";

interface TextSettingProps {
  name: string;
  placeholder?: string;
  warning?: string;
  /** Buttons after the field. */
  children?: ReactNode;
  className?: string;
}

/** A line of text, a masked secret or a plain number with its name above and its meaning below. */
export function TextSetting({ name, placeholder, warning, children, className }: TextSettingProps) {
  const t = useTranslations("properties");
  const setting = useSetting(name);
  const [revealed, setRevealed] = useState(false);
  const { field, id, value, locked, absent, error, set } = setting;
  if (absent) return null;
  const secret = field.kind === "secret";
  // In a password or seed a typed `\n` is two characters, unless the value has a line break, which shows so.
  const typed = (text: string) => set(field.kind === "text" || value.includes("\n") ? fromInput(text) : text);
  if (field.kind === "number") {
    return (
      <div className={cn("grid min-w-0 content-start gap-0.5", className)}>
        <div className="flex min-h-8 items-center justify-between gap-3">
          <label htmlFor={id} className="min-w-0">
            <SettingName setting={setting} />
          </label>
          <NumberInput id={id} value={value} disabled={locked} invalid={error !== undefined} onChange={set} />
        </div>
        <SettingHint setting={setting} warning={warning} />
      </div>
    );
  }
  return (
    <div className={cn("grid min-w-0 content-start gap-1.5", className)}>
      <label htmlFor={id} className="min-w-0">
        <SettingName setting={setting} />
      </label>
      <div className="flex gap-2">
        <Input
          id={id}
          type={secret && !revealed ? "password" : "text"}
          autoComplete="off"
          spellCheck={false}
          value={toInput(value)}
          placeholder={placeholder}
          disabled={locked}
          aria-describedby={`${id}-hint`}
          onChange={(event) => typed(event.target.value)}
          className={cn("min-w-0 flex-1", field.kind !== "text" && "font-mono")}
        />
        {secret && (
          <Button type="button" variant="outline" size="icon" onClick={() => setRevealed(!revealed)} aria-label={t(revealed ? "hide" : "reveal")}>
            {revealed ? <EyeOff /> : <Eye />}
          </Button>
        )}
        {children}
      </div>
      <SettingHint setting={setting} warning={warning} />
    </div>
  );
}
