import { useId } from "react";
import type { ActionError } from "volt-rs/actions";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";

export interface FieldProps {
  name: string;
  label: string;
  type?: "text" | "email" | "password" | "url" | "file" | "number" | "date" | "textarea";
  /** Visible lines of a `textarea`. */
  rows?: number;
  /** File types a `file` input offers, such as `.json,.yaml`. */
  accept?: string;
  /** Turns the field into a select of these values. */
  options?: { value: string; label: string }[];
  /** Muted text under the label, such as the meaning of a game variable. */
  hint?: string;
  /** Bounds of a `number` input; the server checks them again. */
  min?: number;
  max?: number;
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
  min,
  max,
  rows,
  autoComplete,
  defaultValue,
  required = true,
  disabled,
  error,
}: FieldProps) {
  // Unique per instance: a page can hold several forms with fields of the same name.
  const id = `${useId()}-${name}`;
  const messages = error?.fieldErrors?.[name] ?? [];
  const hintId = hint ? `${id}-hint` : undefined;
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
  return (
    <div className="grid gap-2">
      <Label htmlFor={id}>{label}</Label>
      {options ? (
        <NativeSelect {...control}>
          {options.map((option) => (
            <NativeSelectOption key={option.value} value={option.value}>
              {option.label}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      ) : type === "textarea" ? (
        <Textarea {...control} rows={rows} spellCheck={false} className="field-sizing-fixed font-mono text-base leading-relaxed md:text-xs" />
      ) : (
        <Input {...control} type={type} accept={accept} min={min} max={max} autoComplete={autoComplete} />
      )}
      {hint && (
        <p id={hintId} className="text-xs leading-relaxed text-muted-foreground">
          {hint}
        </p>
      )}
      {messages.map((message, i) => (
        <p key={message} id={errorIds[i]} className="text-xs text-danger">
          {message}
        </p>
      ))}
    </div>
  );
}
