import type { LucideIcon } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useActionState, type Action } from "volt-rs/actions";

import { FormField, type FieldProps } from "@/components/forms/form-field";
import { FormSection } from "@/components/forms/form-section";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

/** A category of fields, shown as a titled section with its fields in a grid. */
export interface FieldGroup {
  id: string;
  title: string;
  description?: string;
  icon?: LucideIcon;
  fields: Omit<FieldProps, "error">[];
  /** Two columns where the section is wide enough; one column otherwise. */
  columns?: 1 | 2;
  /** Starts closed: settings with defaults that suit most people. */
  advanced?: boolean;
}

interface ActionFormProps<Input, Output> {
  /** A Rust action; it may redirect on success or return a `{ message }` notice. */
  action: Action<Input, Output>;
  fields?: Omit<FieldProps, "error">[];
  /** Sections of fields, for longer forms; rendered before `fields` and `children`. */
  groups?: FieldGroup[];
  submit: string;
  /** Two columns for `fields` where the form is wide enough. */
  columns?: 1 | 2;
  /** Muted text beside the button of a grouped form, such as when the change applies. */
  note?: string;
  /** Hidden inputs, such as `next` or a token. */
  hidden?: Record<string, string | undefined>;
  variant?: "default" | "destructive" | "outline";
  /** Stretch the submit button across the form, as on the sign-in pages. */
  block?: boolean;
  className?: string;
  children?: ReactNode;
  /** Shown under the form after a successful action that returns data, such as a command to copy. */
  result?: (output: Output) => ReactNode;
}

/**
 * A form bound to a Rust action: posts without JavaScript too, shows validation errors under their fields,
 * other errors above the button, and the `message` of a returned notice, each in the page's language when known.
 */
export function ActionForm<Input, Output>({
  action,
  fields = [],
  groups = [],
  submit,
  columns = 1,
  note,
  hidden = {},
  variant = "default",
  block = false,
  className,
  children,
  result,
}: ActionFormProps<Input, Output>) {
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
  // A select keeps its first default after React resets the form, so it is remounted with the typed value.
  const field = (props: Omit<FieldProps, "error">) => (
    <FormField
      key={props.options ? `${props.name}:${typed[props.name] ?? ""}` : props.name}
      {...props}
      defaultValue={props.type === "password" || props.type === "file" ? undefined : (typed[props.name] ?? props.defaultValue)}
      error={error}
    />
  );
  const grouped = groups.length > 0;
  const shown = new Set([...fields, ...groups.flatMap((group) => group.fields)].map((props) => props.name));
  // Errors of fields this form does not render, such as an image the egg no longer offers, go above the button.
  const unplaced = Object.entries(error?.fieldErrors ?? {})
    .filter(([name]) => !shown.has(name))
    .flatMap(([, messages]) => messages);
  const button = (
    <Button type="submit" variant={variant} disabled={pending} className={block ? "w-full" : "justify-self-start"}>
      {submit}
    </Button>
  );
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
  return (
    <form action={formAction} className={cn("grid gap-4", className)}>
      {Object.entries(hidden).map(([name, value]) =>
        value === undefined ? null : <input key={name} type="hidden" name={name} value={value} />,
      )}
      {grouped && (
        <div>
          {groups.map((group) => (
            <FormSection key={group.id} title={group.title} description={group.description} icon={group.icon} advanced={group.advanced}>
              <div className={cn("grid items-start gap-4", group.columns === 2 && "@md:grid-cols-2")}>
                {group.fields.map(field)}
              </div>
            </FormSection>
          ))}
        </div>
      )}
      {grouped && children && <div className="grid gap-4 empty:hidden">{children}</div>}
      {columns === 2 ? (
        <div className="@container">
          <div className="grid items-start gap-4 @md:grid-cols-2">{fields.map(field)}</div>
        </div>
      ) : (
        fields.map(field)
      )}
      {!grouped && children}
      {grouped ? (
        <div className="sticky bottom-0 z-10 -mx-5 -mb-5 flex flex-wrap items-center justify-end gap-3 rounded-b-2xl border-t bg-card/95 px-5 py-3 backdrop-blur @xl:-mx-6 @xl:-mb-6 @xl:px-6">
          {note && <p className="mr-auto text-sm text-muted-foreground">{note}</p>}
          {status}
          {button}
        </div>
      ) : (
        <>
          {status}
          {button}
        </>
      )}
      {state && !error && result?.(state as Output)}
    </form>
  );
}
