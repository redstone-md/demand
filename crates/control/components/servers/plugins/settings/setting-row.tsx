import type { SettingField } from "@volt/api";
import { useId } from "react";
import { useTranslations } from "use-intl";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";

/** Longer texts get a line of their own under their name. */
const SHORT = 24;

interface SettingRowProps {
  field: SettingField;
  value: string;
  label: string;
  onChange: (value: string) => void;
}

/** One value of a plugin's settings with the control that fits its kind. */
export function SettingRow({ field, value, label, onChange }: SettingRowProps) {
  const t = useTranslations("plugins.sheet");
  const id = useId();
  const numeric = field.kind === "integer" || field.kind === "number";
  const wide = field.kind === "list" || (field.kind === "text" && field.value.length > SHORT);
  const changed = value !== field.value;
  return (
    <div className={cn("flex gap-x-6 gap-y-2 py-3", wide ? "flex-col" : "items-center justify-between")}>
      <div className="min-w-0 flex-1">
        <Label htmlFor={id} className="block leading-snug font-medium break-words">
          {label}
          {changed && (
            <span className="ml-1.5 inline-block size-1.5 rounded-full bg-primary align-middle">
              <span className="sr-only">{t("fieldChanged")}</span>
            </span>
          )}
        </Label>
        {field.kind === "list" && <p className="text-xs text-muted-foreground">{t("list")}</p>}
      </div>
      {field.kind === "switch" ? (
        <Switch id={id} checked={value === "true"} onCheckedChange={(on) => onChange(String(on))} />
      ) : field.kind === "list" || value.includes("\n") ? (
        <Textarea id={id} value={value} onChange={(event) => onChange(event.target.value)} className="max-h-60 font-mono" spellCheck={false} />
      ) : (
        <Input
          id={id}
          value={value}
          // A number field would round a Steam id.
          inputMode={field.kind === "integer" ? "numeric" : numeric ? "decimal" : undefined}
          onChange={(event) => onChange(event.target.value)}
          className={cn(numeric ? "w-28 shrink-0 text-right tabular-nums @md:w-40" : wide ? "w-full" : "w-36 shrink-0 @md:w-56")}
          spellCheck={false}
          autoComplete="off"
        />
      )}
    </div>
  );
}
