import { useState, type ReactNode } from "react";
import { useActionState, type Action } from "volt-rs/actions";

import { FormField, type FieldProps } from "@/components/forms/form-field";
import { useServerText } from "@/lib/i18n/server-text";

export type Field = Omit<FieldProps, "error"> & {
  /** Takes the whole row of a step with two columns. */
  wide?: boolean;
};

/**
 * The state of a form bound to a Rust action: its `formAction`, fields that keep what was typed and show their
 * errors, and the messages that belong to no field. `shown` names the fields the form renders.
 */
export function useActionForm<Input, Output>(action: Action<Input, Output>, shown: string[]) {
  const [state, dispatch, pending, error] = useActionState(action, null);
  const text = useServerText();
  // React resets a form after its action; keeping what was typed lets a failed submit be corrected in place.
  const [typed, setTyped] = useState<Record<string, string>>({});
  const formAction = (formData: FormData) => {
    const values: Record<string, string> = {};
    formData.forEach((value, name) => {
      if (typeof value === "string") values[name] = value;
    });
    setTyped(values);
    // Every volt action also takes FormData, which is what a form submits.
    (dispatch as (formData: FormData) => void)(formData);
  };
  const notice = (state as { message?: string } | null)?.message;
  // A select, a switch and a slider keep their first default after React resets the form, so they are remounted with the typed value.
  const field = ({ wide: _, ...props }: Field): ReactNode => (
    <FormField
      key={props.options || props.type === "switch" || props.type === "range" ? `${props.name}:${typed[props.name] ?? ""}` : props.name}
      {...props}
      defaultValue={props.type === "password" || props.type === "file" ? undefined : (typed[props.name] ?? props.defaultValue)}
      error={error}
    />
  );
  const names = new Set(shown);
  // Errors of fields this form does not render, such as an image the egg no longer offers, go above the button.
  const unplaced = Object.entries(error?.fieldErrors ?? {})
    .filter(([name]) => !names.has(name))
    .flatMap(([, messages]) => messages);
  const status = (
    <>
      {error && !error.fieldErrors && (
        <p role="alert" className="text-sm text-danger">
          {text(error.message)}
        </p>
      )}
      {unplaced.map((message) => (
        <p key={message} role="alert" className="text-sm text-danger">
          {text(message)}
        </p>
      ))}
      {notice && !error && (
        <p role="status" className="text-sm text-muted-foreground">
          {text(notice)}
        </p>
      )}
    </>
  );
  return { state, error, pending, formAction, field, status };
}
