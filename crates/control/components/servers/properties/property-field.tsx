import { Dices, Eye, EyeOff, Lock, TriangleAlert } from "lucide-react";
import { useId, useState, type ReactNode } from "react";
import { useMessages, useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

import { fromInput, numberError, toInput } from "./draft";
import { MotdToolbar } from "./motd-toolbar";
import { LEGACY_DIFFICULTY, messageId, type FieldDef, type OptionId } from "./schema";

export interface PropertyFieldProps {
  field: FieldDef;
  value: string;
  changed: boolean;
  onChange: (value: string) => void;
  /** Demand writes this key before every start. */
  managed?: boolean;
  warning?: string;
  /** Show range errors without waiting for blur, after a save attempt. */
  showErrors?: boolean;
  /** Under the input, such as the MOTD preview. */
  children?: ReactNode;
}

/** A random signed 64-bit seed, as the game would pick one. */
function randomSeed() {
  const value = new BigInt64Array(1);
  crypto.getRandomValues(value);
  return value[0].toString();
}

/** The choices of a select: the older spellings when the file uses one, and an unknown value as it is. */
function choices(field: FieldDef, value: string): { shown: string; options: string[] } {
  const shown = field.key === "difficulty" ? (LEGACY_DIFFICULTY[value.trim()] ?? value) : value;
  const base = field.legacy?.includes(shown) ? [...field.legacy] : [...(field.options ?? [])];
  return { shown, options: base.includes(shown) ? base : [shown, ...base] };
}

/** One typed key: label, changed mark, the input for its kind, hint, error and warning. */
export function PropertyField({ field, value, changed, onChange, managed, warning, showErrors, children }: PropertyFieldProps) {
  const t = useTranslations("properties");
  const { properties: messages } = useMessages();
  const id = `${useId()}-${field.key}`;
  const [touched, setTouched] = useState(false);
  const [revealed, setRevealed] = useState(false);
  const name = messageId(field.key);
  const hint = managed ? t("managed") : t(`fields.${name}.hint`);
  const error = field.kind === "number" && changed && (touched || showErrors) ? numberError(field, value) : null;
  const errorText = error && t(`errors.${error}`, { min: field.min ?? 0, max: field.max ?? 0 });
  const describedBy = `${id}-hint`;
  const control = { id, disabled: managed, "aria-describedby": error ? `${describedBy} ${id}-error` : describedBy, "aria-invalid": error ? true : undefined };

  let input: ReactNode;
  switch (field.kind) {
    case "switch":
      input = (
        <Switch {...control} checked={value.trim().toLowerCase() === "true"} onCheckedChange={(on) => onChange(on ? "true" : "false")} />
      );
      break;
    case "select": {
      const { shown, options } = choices(field, value);
      input = (
        <NativeSelect {...control} value={shown} onChange={(event) => onChange(event.target.value)}>
          {options.map((option) => (
            <NativeSelectOption key={option} value={option}>
              {option in messages.options ? t(`options.${option as OptionId}`) : option}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      );
      break;
    }
    case "seed":
      input = (
        <div className="flex flex-wrap gap-2">
          <Input {...control} value={value} onChange={(event) => onChange(event.target.value)} className="font-mono" placeholder={t("seedRandom")} />
          <Button type="button" variant="outline" onClick={() => onChange(randomSeed())} disabled={managed}>
            <Dices /> <span className="@max-xl:sr-only">{t("random")}</span>
          </Button>
        </div>
      );
      break;
    case "secret":
      input = (
        <div className="flex flex-wrap gap-2">
          <Input
            {...control}
            type={revealed ? "text" : "password"}
            autoComplete="off"
            value={value}
            onChange={(event) => onChange(event.target.value)}
            className="font-mono"
          />
          <Button type="button" variant="outline" size="icon" onClick={() => setRevealed(!revealed)} aria-label={t(revealed ? "hide" : "reveal")}>
            {revealed ? <EyeOff /> : <Eye />}
          </Button>
        </div>
      );
      break;
    default:
      input = (
        <Input
          {...control}
          inputMode={field.kind === "number" ? "numeric" : undefined}
          value={field.kind === "number" ? value : toInput(value)}
          onChange={(event) => onChange(field.kind === "number" ? event.target.value : fromInput(event.target.value))}
          onBlur={() => setTouched(true)}
          className={cn(field.kind === "number" && "tabular-nums")}
        />
      );
  }

  const label = (
    <div className="flex min-w-0 items-center gap-2">
      <Label htmlFor={id}>{t(`fields.${name}.label`)}</Label>
      {managed && <Lock className="size-3.5 text-muted-foreground" aria-hidden="true" />}
      {changed && (
        <span className="rounded-full bg-primary/15 px-1.5 text-[0.6875rem] font-medium text-link">{t("changed")}</span>
      )}
      <code className="ml-auto hidden truncate font-mono text-[0.6875rem] text-muted-foreground @xl:block">{field.key}</code>
    </div>
  );
  return (
    <div className={cn("grid content-start gap-2", field.wide && "@xl:col-span-2")}>
      {field.kind === "switch" ? (
        <div className="flex items-center justify-between gap-4 rounded-lg border bg-background/40 px-3 py-2.5">
          {label}
          {input}
        </div>
      ) : (
        <>
          {label}
          {field.kind === "motd" && <MotdToolbar inputId={id} value={value} onChange={onChange} />}
          {input}
        </>
      )}
      <p id={describedBy} className="text-xs leading-relaxed text-muted-foreground empty:hidden">
        {hint}
      </p>
      {errorText && <p id={`${id}-error`} className="text-xs text-danger">{errorText}</p>}
      {warning && (
        <p className="flex items-start gap-1.5 text-xs leading-relaxed text-chart-4">
          <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" /> {warning}
        </p>
      )}
      {children}
    </div>
  );
}
