import { ChevronDown, type LucideIcon } from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";
import type { Action } from "volt-rs/actions";

import { SettingHeader, settingCard } from "@/components/app/setting-card";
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
  /** The form is a card of its own, with its button in the card's last line. */
  card?: boolean;
  /** Fields few people need, folded away under this label. */
  more?: { label: string; fields: Field[] };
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
  card = false,
  more,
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
  const shown = [...fields, ...(more?.fields ?? []), ...groups.flatMap((group) => group.fields)].map((props) => props.name);
  const { state, error, pending, formAction, field, status } = useActionForm(action, shown);
  const grouped = groups.length > 0;
  const refused = groups.find((group) => group.fields.some((own) => error?.fieldErrors?.[own.name]))?.id;
  useEffect(() => {
    if (refused) onGroup?.(refused);
    // Only a new answer moves the reader.
  }, [error]);
  const extra = useRef<HTMLDetailsElement>(null);
  const wrongInMore = more?.fields.some(({ name }) => error?.fieldErrors?.[name]) ?? false;
  useEffect(() => {
    if (wrongInMore && extra.current) extra.current.open = true;
    // Every new answer opens it again, also after the reader closed it.
  }, [error]);
  useEffect(() => {
    if (state) onDone?.();
    // Only a new answer counts.
  }, [state]);
  const cell = (props: Field) =>
    props.wide ? (
      <div key={props.name} className="col-span-full min-w-0">
        {field(props)}
      </div>
    ) : (
      field(props)
    );
  const button = (
    <Button type="submit" variant={variant} disabled={pending} className={block ? "w-full" : "justify-self-start"}>
      {submit}
    </Button>
  );
  return (
    <form action={formAction} className={cn(card ? settingCard : only ? "flex min-h-0 flex-1 flex-col" : "grid gap-4", className)}>
      <HiddenInputs values={hidden} />
      {grouped && (
        <div className={cn(card ? "flex-1 p-5" : only && "min-h-0 flex-1 overflow-y-auto overscroll-contain p-5 @xl:p-6")}>
          {groups.map(({ id, columns: count = 1, fields: own, ...section }) => {
            const hide = only !== undefined && id !== only;
            const grid = (
              <div className={cn("grid items-start gap-x-4 gap-y-5", count > 1 && "@lg:grid-cols-2", count === 3 && "@4xl:grid-cols-3")}>
                {own.map(cell)}
              </div>
            );
            return card ? (
              <section key={id} hidden={hide} onInvalidCapture={() => onGroup?.(id)} className="grid gap-5 [&[hidden]]:hidden">
                <SettingHeader {...section} />
                {grid}
              </section>
            ) : (
              <FormSection key={id} {...section} hidden={hide} stacked={only !== undefined} onInvalid={() => onGroup?.(id)}>
                {grid}
              </FormSection>
            );
          })}
          {children && <div className={"grid gap-4 pt-5 empty:hidden"}>{children}</div>}
        </div>
      )}
      {columns === 2 ? (
        <div className="@container">
          <div className="grid items-start gap-4 @md:grid-cols-2">{fields.map(cell)}</div>
        </div>
      ) : (
        fields.map(field)
      )}
      {!grouped && children}
      {more && (
        // Opens by itself when something in it is wrong.
        <details ref={extra} open={wrongInMore || undefined} className="group rounded-xl border">
          <summary className="flex cursor-pointer items-center justify-between gap-3 rounded-xl px-4 py-3 text-sm font-medium outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 [&::-webkit-details-marker]:hidden">
            {more.label}
            <ChevronDown aria-hidden="true" className="size-4 text-muted-foreground transition-transform group-open:rotate-180 motion-reduce:transition-none" />
          </summary>
          <div className="@container px-4 pt-1 pb-4">
            <div className="grid items-start gap-4 @sm:grid-cols-2">{more.fields.map(cell)}</div>
          </div>
        </details>
      )}
      {grouped ? (
        <div className={cn(
            "flex shrink-0 flex-wrap items-center justify-end gap-3 border-t px-5 py-3",
            !card && "@xl:px-6",
            !card && !only && "sticky bottom-0 z-10 -mx-5 -mb-5 rounded-b-2xl bg-card/95 backdrop-blur @xl:-mx-6 @xl:-mb-6",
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
