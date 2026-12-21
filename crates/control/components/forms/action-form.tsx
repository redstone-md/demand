import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import type { Action } from "volt-rs/actions";

import { FormSection } from "@/components/forms/form-section";
import { HiddenInputs } from "@/components/forms/hidden-inputs";
import { useActionForm, type Field } from "@/components/forms/use-action-form";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** A category of fields, shown as a titled section with its fields in a grid. */
export interface FieldGroup {
  id: string;
  title: string;
  description?: string;
  icon?: LucideIcon;
  fields: Field[];
  /** Two columns where the section is wide enough; one column otherwise. */
  columns?: 1 | 2;
}

interface ActionFormProps<Input, Output> {
  /** A Rust action; it may redirect on success or return a `{ message }` notice. */
  action: Action<Input, Output>;
  fields?: Field[];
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
  const shown = [...fields, ...groups.flatMap((group) => group.fields)].map((props) => props.name);
  const { state, error, pending, formAction, field, status } = useActionForm(action, shown);
  const grouped = groups.length > 0;
  const button = (
    <Button type="submit" variant={variant} disabled={pending} className={block ? "w-full" : "justify-self-start"}>
      {submit}
    </Button>
  );
  return (
    <form action={formAction} className={cn("grid gap-4", className)}>
      <HiddenInputs values={hidden} />
      {grouped && (
        <div>
          {groups.map(({ id, columns: count, fields: own, ...section }) => (
            <FormSection key={id} {...section}>
              <div className={cn("grid items-start gap-x-4 gap-y-5", count === 2 && "@md:grid-cols-2")}>{own.map(field)}</div>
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
