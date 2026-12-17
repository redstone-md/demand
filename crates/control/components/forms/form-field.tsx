import type { ActionError } from "volt-rs/actions";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

export interface FieldProps {
  name: string;
  label: string;
  type?: "text" | "email" | "password" | "url" | "file";
  /** File types a `file` input offers, such as `.json,.yaml`. */
  accept?: string;
  autoComplete?: string;
  defaultValue?: string;
  required?: boolean;
  /** The action error whose field messages belong under this input. */
  error?: ActionError | null;
}

/** A labelled input with the Rust validation messages for its field. */
export function FormField({
  name,
  label,
  type = "text",
  accept,
  autoComplete,
  defaultValue,
  required = true,
  error,
}: FieldProps) {
  const messages = error?.fieldErrors?.[name] ?? [];
  return (
    <div className="grid gap-2">
      <Label htmlFor={name}>{label}</Label>
      <Input
        id={name}
        name={name}
        type={type}
        accept={accept}
        autoComplete={autoComplete}
        defaultValue={defaultValue}
        required={required}
        aria-invalid={messages.length > 0 || undefined}
        aria-describedby={messages.length > 0 ? messages.map((_, i) => `${name}-error-${i}`).join(" ") : undefined}
      />
      {messages.map((message, i) => (
        <p key={message} id={`${name}-error-${i}`} className="text-xs text-destructive">
          {message}
        </p>
      ))}
    </div>
  );
}
