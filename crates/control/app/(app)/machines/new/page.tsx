import { addMachine, type JoinCommand, type PageProps } from "@volt/api";
import { ArrowLeft, Download, KeyRound, Play, Terminal } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { ActionForm } from "@/components/forms/action-form";
import { CommandBlock } from "@/components/machines/command-block";
import { formatMoment } from "@/components/machines/format";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Add a machine" };

const RUN_COMMAND = "demand-agent run";

/** Issues a one-time join command and explains the three steps on the machine. */
export default function AddMachinePage({ data }: PageProps<"/machines/new">) {
  const t = useTranslations("machines.add");
  const locale = useLocale();
  const steps = [
    { id: "install", icon: Download, title: t("installTitle"), text: t("installText") },
    { id: "join", icon: KeyRound, title: t("joinTitle"), text: t("joinText", { minutes: data.tokenMinutes }) },
    { id: "run", icon: Play, title: t("runTitle"), text: t("runText") },
  ];
  const issued = (output: JoinCommand) => (
    <div className="grid gap-3 rounded-xl border border-primary/40 bg-primary/10 p-4">
      <div>
        <h2 className="flex items-center gap-2 font-semibold">
          <Terminal className="size-4" aria-hidden="true" /> {t("resultTitle")}
        </h2>
        <p className="text-sm text-muted-foreground">
          {t("resultText", { time: formatMoment(output.expiresAt, locale) })}
        </p>
      </div>
      <CommandBlock command={output.command} />
      <p className="text-sm text-muted-foreground">{t("then")}</p>
      <CommandBlock command={RUN_COMMAND} />
      <Button asChild variant="outline" className="justify-self-start">
        <Link href="/machines">{t("done")}</Link>
      </Button>
    </div>
  );
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader
        title={t("title")}
        description={t("lead")}
        actions={
          <Button asChild variant="outline">
            <Link href="/machines">
              <ArrowLeft /> {t("back")}
            </Link>
          </Button>
        }
      />
      <div className="grid items-start gap-3.5 lg:grid-cols-5">
        <section className="rounded-2xl border bg-card p-5 sm:p-6 lg:col-span-3">
          <ActionForm
            action={addMachine}
            submit={t("submit")}
            fields={[{ name: "name", label: t("name"), hint: t("nameHint"), required: true }]}
            result={issued}
          />
        </section>
        <ol className="grid gap-3.5 lg:col-span-2">
          {steps.map((step, index) => (
            <li key={step.id} className="flex gap-3 rounded-2xl border bg-card p-5">
              <span
                className="flex size-8 shrink-0 items-center justify-center rounded-full border bg-muted/40 text-sm font-semibold tabular-nums"
                aria-hidden="true"
              >
                {index + 1}
              </span>
              <div className="min-w-0 space-y-1">
                <h2 className="flex items-center gap-2 font-semibold">
                  <step.icon className="size-4 text-muted-foreground" aria-hidden="true" /> {step.title}
                </h2>
                <p className="text-sm leading-relaxed text-muted-foreground">{step.text}</p>
              </div>
            </li>
          ))}
        </ol>
      </div>
    </div>
  );
}
