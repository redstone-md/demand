import type { LucideIcon } from "lucide-react";
import { useEffect, type ReactNode } from "react";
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
  /** Columns where the section is wide enough; one column otherwise. */
  columns?: 1 | 2 | 3;
}

interface ActionFormProps<Input, Output> {
  /** A Rust action; it may redirect on success or return a `{ message }` notice. */
  action: Action<Input, Output>;
  fields?: Field[];
  /** Sections of fields, for longer forms; rendered before `fields` and `children`. */
  groups?: FieldGroup[];
  /** Shows only this group; the others stay in the form and are sent with it. */
  only?: string;
  /** Asks for the group of a field that is wrong, when `only` hides it. */
  onGroup?: (id: string) => void;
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
  /** Called after each successful action, such as to close the dialog around the form. */
  onDone?: () => void;
}

/**
 * A form bound to a Rust action: posts without JavaScript too, shows validation errors under their fields,
 * other errors above the button, and the `message` of a returned notice, each in the page's language when known.
 */
export function ActionForm<Input, Output>({
  action,
  fields = [],
  groups = [],
  only,
  onGroup,
  submit,
  columns = 1,
  note,
  hidden = {},
  variant = "default",
  block = false,
  className,
  children,
  result,
  onDone,
}: ActionFormProps<Input, Output>) {
  const shown = [...fields, ...groups.flatMap((group) => group.fields)].map((props) => props.name);
  const { state, error, pending, formAction, field, status } = useActionForm(action, shown);
  const grouped = groups.length > 0;
  const refused = groups.find((group) => group.fields.some((own) => error?.fieldErrors?.[own.name]))?.id;
  useEffect(() => {
    if (refused) onGroup?.(refused);
    // Only a new answer moves the reader.
  }, [error]);
  useEffect(() => {
    if (state) onDone?.();
    // Only a new answer counts.
  }, [state]);
  const button = (
    <Button type="submit" variant={variant} disabled={pending} className={block ? "w-full" : "justify-self-start"}>
      {submit}
    </Button>
  );
  return (
    <form action={formAction} className={cn(only ? "flex min-h-0 flex-1 flex-col" : "grid gap-4", className)}>
      <HiddenInputs values={hidden} />
      {grouped && (
        <div className={cn(only && "min-h-0 flex-1 overflow-y-auto overscroll-contain p-5 @xl:p-6")}>
          {groups.map(({ id, columns: count, fields: own, ...section }) => (
            <FormSection key={id} {...section} hidden={only !== undefined && id !== only} stacked={only !== undefined} onInvalid={() => onGroup?.(id)}>
              <div className={cn("grid items-start gap-x-4 gap-y-5", count !== undefined && count > 1 && "@md:grid-cols-2", count === 3 && "@4xl:grid-cols-3")}>{own.map(field)}</div>
            </FormSection>
          ))}
          {children && <div className={"grid gap-4 pt-5 empty:hidden"}>{children}</div>}
        </div>
      )}
      {columns === 2 ? (
        <div className="@container">
          <div className="grid items-start gap-4 @md:grid-cols-2">{fields.map(field)}</div>
        </div>
      ) : (
        fields.map(field)
      )}
      {!grouped && children}
      {grouped ? (
        <div className={cn(
            "flex shrink-0 flex-wrap items-center justify-end gap-3 border-t px-5 py-3 @xl:px-6",
            !only && "sticky bottom-0 z-10 -mx-5 -mb-5 rounded-b-2xl bg-card/95 backdrop-blur @xl:-mx-6 @xl:-mb-6",
          )}>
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
