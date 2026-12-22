import { ArrowLeft, ArrowRight, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import type { Action } from "volt-rs/actions";

import { HiddenInputs } from "@/components/forms/hidden-inputs";
import { StepTrack } from "@/components/forms/step-track";
import { Stepper, type StepMark } from "@/components/forms/stepper";
import { useActionForm, type Field } from "@/components/forms/use-action-form";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** What fits one step without scrolling at a usual window size. */
export const FIELDS_PER_STEP = 6;

export interface FormStep {
  id: string;
  /** The mark this step belongs to; steps that share one are its parts. */
  mark: string;
  title: string;
  lead?: string;
  icon?: LucideIcon;
  fields: Field[];
  columns?: 1 | 2;
  /** Shown under the fields. */
  content?: ReactNode;
}

interface StepFormProps<Input, Output> {
  action: Action<Input, Output>;
  steps: FormStep[];
  marks: StepMark[];
  hidden?: Record<string, string | undefined>;
  submit: string;
  /** The button that goes to the last step at once, for those who keep the defaults. */
  skip?: string;
  /** Stays beside the steps on wide windows, such as a preview of the result. */
  aside?: ReactNode;
}

/** A form split into steps that slide sideways, so no step needs scrolling. Sends every step at the last one. */
export function StepForm<Input, Output>({ action, steps, marks, hidden = {}, submit, skip, aside }: StepFormProps<Input, Output>) {
  const t = useTranslations("common.steps");
  const [step, setStep] = useState(0);
  const form = useRef<HTMLFormElement>(null);
  const { error, pending, formAction, field, status } = useActionForm(action, steps.flatMap((item) => item.fields.map((own) => own.name)));
  const last = step === steps.length - 1;

  // A field the server refused is shown on its step.
  useEffect(() => {
    const wrong = steps.findIndex((item) => item.fields.some((own) => error?.fieldErrors?.[own.name]));
    if (wrong >= 0) setStep(wrong);
    // Only a new answer moves the reader.
  }, [error]);

  /** Moves to `target`, or to the first step before it with a value the browser finds wrong. */
  const go = (target: number) => {
    for (let index = step; index < target; index++) {
      const wrong = steps[index].fields
        .map((own) => form.current?.elements.namedItem(own.name))
        .find((control) => control instanceof HTMLElement && "checkValidity" in control && !(control as HTMLInputElement).checkValidity());
      if (wrong) {
        setStep(index);
        if (index === step) (wrong as HTMLInputElement).reportValidity();
        return;
      }
    }
    setStep(target);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || last || !(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    go(step + 1);
  };

  const mark = marks.findIndex((item) => item.id === steps[step].mark);
  return (
    <form ref={form} action={formAction} onKeyDown={onKeyDown} className={cn("grid min-h-0 flex-1 gap-4", aside && "@5xl:grid-cols-[minmax(0,1fr)_20rem]")}>
      <HiddenInputs values={hidden} />
      <section data-reveal className="@container flex min-h-0 min-w-0 flex-col rounded-2xl border bg-card">
        <div className="border-b px-5 py-4 @4xl:px-8">
          <Stepper label={t("label")} steps={marks} current={mark} onPick={(index) => setStep(steps.findIndex((item) => item.mark === marks[index].id))} />
        </div>
        <StepTrack
          step={step}
          onStep={go}
          className="flex-1"
          panels={steps.map((item) => ({ id: item.id, content: <Panel step={item} field={field} part={partOf(steps, item)} /> }))}
        />
        <div className="flex items-center gap-2 border-t px-5 py-3.5 @4xl:px-8">
          <Button type="button" variant="ghost" onClick={() => setStep(step - 1)} className={cn("@max-md:px-2.5", step === 0 && "invisible")}>
            <ArrowLeft /> <span className="@max-md:sr-only">{t("back")}</span>
          </Button>
          <div className="ml-auto flex flex-wrap items-center justify-end gap-2">
            {status}
            {skip && !last && step < steps.length - 2 && (
              <Button type="button" variant="ghost" onClick={() => go(steps.length - 1)}>
                {skip}
              </Button>
            )}
            {last ? (
              <Button key="submit" type="submit" size="lg" disabled={pending}>
                {submit}
              </Button>
            ) : (
              <Button key="next" type="button" size="lg" onClick={() => go(step + 1)}>
                {t("next")} <ArrowRight />
              </Button>
            )}
          </div>
        </div>
      </section>
      {aside && <aside className="min-w-0 @max-5xl:hidden">{aside}</aside>}
    </form>
  );
}

/** "2 / 3" for a step that is one part of several under the same mark. */
function partOf(steps: FormStep[], step: FormStep): string | null {
  const parts = steps.filter((item) => item.mark === step.mark);
  return parts.length > 1 ? `${parts.indexOf(step) + 1} / ${parts.length}` : null;
}

function Panel({ step, field, part }: { step: FormStep; field: (own: Field) => ReactNode; part: string | null }) {
  const { title, lead, icon: Icon, fields, columns = 2, content } = step;
  return (
    <div className="mx-auto grid w-full max-w-3xl content-center gap-7 px-5 py-6 @2xl:tall:min-h-full @4xl:px-8">
      <header data-step-part className="flex items-center gap-4">
        {Icon && (
          <span className="grid size-12 shrink-0 place-items-center rounded-2xl bg-primary/15 text-link" aria-hidden="true">
            <Icon className="size-6" />
          </span>
        )}
        <div className="min-w-0">
          <h2 className="flex items-baseline gap-2.5 text-xl font-semibold tracking-tight">
            {title}
            {part && <span className="text-sm font-normal text-muted-foreground tabular-nums">{part}</span>}
          </h2>
          {lead && <p className="text-sm leading-relaxed text-muted-foreground">{lead}</p>}
        </div>
      </header>
      {fields.length > 0 && (
        <div className={cn("grid items-start gap-x-5 gap-y-5", columns === 2 && "@2xl:grid-cols-2")}>
          {fields.map((own) => (
            <div key={own.name} data-step-part className={cn("min-w-0", own.wide && "@2xl:col-span-2")}>
              {field(own)}
            </div>
          ))}
        </div>
      )}
      {content && <div data-step-part>{content}</div>}
    </div>
  );
}
