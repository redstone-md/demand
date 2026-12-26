import { useId } from "react";
import type { ActionError } from "volt-rs/actions";

import { ChoiceCards, type Choice } from "@/components/forms/choice-cards";
import { MemoryField } from "@/components/forms/memory-field";
import { RangeInput, SecretInput, slides, SwitchInput } from "@/components/forms/setting-inputs";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import { useServerText } from "@/lib/i18n/server-text";

export interface FieldProps {
  name: string;
  label: string;
  /** `memory` is MiB with a slider and common sizes. `cards` shows few `options` as radio cards. A `checkbox` sends `on` when ticked and nothing otherwise; `defaultValue` `on` ticks it. A `switch` always sends one of its `values`. A `secret` shows its value when asked. A `range` is a `number` with a slider when its bounds are near. */
  type?: "text" | "email" | "password" | "url" | "file" | "number" | "date" | "textarea" | "checkbox" | "memory" | "cards" | "switch" | "secret" | "range";
  /** What a `switch` sends. */
  values?: { on: string; off: string };
  /** Values to pick from in a text input that takes any. */
  suggestions?: Choice[];
  /** Visible lines of a `textarea`. */
  rows?: number;
  /** File types a `file` input offers, such as `.json,.yaml`. */
  accept?: string;
  /** Turns the field into a select of these values. */
  options?: Choice[];
  /** Muted text under the label, such as the meaning of a game variable. */
  hint?: string;
  /** What an empty text input stands for. */
  placeholder?: string;
  /** A link shown after the hint, such as the terms a checkbox accepts. */
  link?: { href: string; label: string };
  /** Bounds of a `number` input; the server checks them again. */
  min?: number;
  max?: number;
  /** `any` lets a `number` have a fraction. */
  step?: number | "any";
  maxLength?: number;
  autoComplete?: string;
  defaultValue?: string;
  required?: boolean;
  /** Shown but not sent with the form. */
  disabled?: boolean;
  /** The action error whose field messages belong under this input. */
  error?: ActionError | null;
}

/** A labelled input or select with the Rust validation messages for its field. */
export function FormField({
  name,
  label,
  type = "text",
  accept,
  options,
  hint,
  placeholder,
  link,
  min,
  max,
  step,
  maxLength,
  values,
  suggestions,
  rows,
  autoComplete,
  defaultValue,
  required = true,
  disabled,
  error,
}: FieldProps) {
  // Unique per instance: a page can hold several forms with fields of the same name.
  const id = `${useId()}-${name}`;
  const text = useServerText();
  const messages = error?.fieldErrors?.[name] ?? [];
  const hintId = hint || link ? `${id}-hint` : undefined;
  const errorIds = messages.map((_, i) => `${id}-error-${i}`);
  const describedBy = [hintId, ...errorIds].filter(Boolean).join(" ") || undefined;
  const control = {
    id,
    name,
    defaultValue,
    required,
    disabled,
    "aria-invalid": messages.length > 0 || undefined,
    "aria-describedby": describedBy,
  };
  const notes = (
    <>
      {(hint || link) && (
        <p id={hintId} className="text-xs leading-relaxed text-muted-foreground">
          {hint}
          {link && (
            <>
              {hint ? " " : null}
              <a href={link.href} target="_blank" rel="noreferrer" className="underline underline-offset-2 hover:text-foreground">
                {link.label}
              </a>
            </>
          )}
        </p>
      )}
      {messages.map((message, i) => (
        <p key={message} id={errorIds[i]} className="text-xs text-danger">
          {text(message)}
        </p>
      ))}
    </>
  );
  if (type === "checkbox") {
    return (
      <div className="grid gap-2">
        <div className="flex items-center gap-2">
          <input
            id={id}
            name={name}
            type="checkbox"
            value="on"
            defaultChecked={defaultValue === "on"}
            required={required}
            disabled={disabled}
            aria-describedby={describedBy}
            className="size-4 shrink-0 accent-primary"
          />
          <Label htmlFor={id}>{label}</Label>
        </div>
        {notes}
      </div>
    );
  }
  if (type === "switch" && values) {
    return (
      <div className="grid gap-1.5">
        <div className="flex min-h-9 items-center justify-between gap-4 rounded-md border px-3 dark:bg-input/30">
          <Label htmlFor={id} className="py-2 leading-snug">
            {label}
          </Label>
          <SwitchInput id={id} name={name} values={values} defaultValue={defaultValue} disabled={disabled} describedBy={describedBy} />
        </div>
        {notes}
      </div>
    );
  }
  return (
    <div className="grid gap-2">
      <Label htmlFor={id}>{label}</Label>
      {options && type === "cards" ? (
        <ChoiceCards id={id} name={name} options={options} defaultValue={defaultValue} describedBy={describedBy} />
      ) : options ? (
        <NativeSelect {...control}>
          {options.map((option) => (
            <NativeSelectOption key={option.value} value={option.value}>
              {option.label}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      ) : type === "memory" ? (
        <MemoryField id={id} name={name} label={label} defaultValue={defaultValue} min={min} max={max} invalid={messages.length > 0} describedBy={describedBy} />
      ) : type === "textarea" ? (
        <Textarea {...control} rows={rows} maxLength={maxLength} spellCheck={false} className="field-sizing-fixed font-mono text-base leading-relaxed md:text-xs" />
      ) : type === "range" && min !== undefined && max !== undefined && slides(min, max, step) ? (
        <RangeInput {...control} label={label} min={min} max={max} step={step} />
      ) : type === "secret" ? (
        <SecretInput {...control} maxLength={maxLength} autoComplete={autoComplete} />
      ) : (
        <>
          <Input {...control} type={type === "range" ? "number" : type} placeholder={placeholder} accept={accept} min={min} max={max} step={step} maxLength={maxLength} autoComplete={autoComplete} list={suggestions && `${id}-list`} />
          {suggestions && (
            <datalist id={`${id}-list`}>
              {suggestions.map((option) => (
                <option key={option.value} value={option.value} label={option.label} />
              ))}
            </datalist>
          )}
        </>
      )}
      {notes}
    </div>
  );
}
