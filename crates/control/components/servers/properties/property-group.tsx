import { Info, SquareTerminal } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import { isChanged, movedToGamerule, valueOf, type Draft, type Saved } from "./draft";
import { PropertyField } from "./property-field";
import { messageId, type GroupDef } from "./schema";

const ACCENT: Record<GroupDef["accent"], { text: string; rule: string }> = {
  "chart-1": { text: "text-chart-1 bg-chart-1/10", rule: "bg-chart-1" },
  "chart-2": { text: "text-chart-2 bg-chart-2/10", rule: "bg-chart-2" },
  "chart-3": { text: "text-chart-3 bg-chart-3/10", rule: "bg-chart-3" },
  "chart-4": { text: "text-chart-4 bg-chart-4/10", rule: "bg-chart-4" },
  "chart-5": { text: "text-chart-5 bg-chart-5/10", rule: "bg-chart-5" },
};

export interface GroupContext {
  saved: Saved;
  draft: Draft;
  /** Keys the egg writes before every start. */
  managed: ReadonlySet<string>;
  showErrors: boolean;
  onChange: (key: string, value: string) => void;
  warningFor: (key: string) => string | undefined;
  /** Shown under a field, such as the MOTD preview under `motd`. */
  extraFor: (key: string) => ReactNode;
}

/** A card of related keys: icon, title, one-line meaning, an optional note, then the fields two per row. */
export function PropertyGroup({ group, context }: { group: GroupDef; context: GroupContext }) {
  const t = useTranslations("properties");
  const { saved, draft } = context;
  const shown = group.fields.filter((field) => !movedToGamerule(field, saved));
  const moved = group.fields.filter((field) => movedToGamerule(field, saved));
  const Icon = group.icon;
  return (
    <section className="relative overflow-hidden rounded-2xl border bg-card p-5 @xl:p-6" aria-labelledby={`group-${group.id}`}>
      <span className={cn("absolute inset-x-0 top-0 h-0.5 opacity-70", ACCENT[group.accent].rule)} aria-hidden="true" />
      <header className="mb-5 flex items-start gap-3">
        <span className={cn("grid size-9 shrink-0 place-items-center rounded-lg", ACCENT[group.accent].text)} aria-hidden="true">
          <Icon className="size-4" />
        </span>
        <div className="min-w-0 space-y-1">
          <h2 id={`group-${group.id}`} className="text-sm font-semibold">
            {t(`groups.${group.id}.title`)}
          </h2>
          <p className="text-sm leading-relaxed text-muted-foreground">{t(`groups.${group.id}.text`)}</p>
          {group.id === "connection" && (
            <p className="flex items-start gap-1.5 pt-1 text-xs leading-relaxed text-muted-foreground">
              <Info className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" /> {t("groups.connection.note")}
            </p>
          )}
        </div>
      </header>
      {moved.length > 0 && (
        <div role="note" className="mb-4 flex items-start gap-2.5 rounded-lg border border-dashed bg-muted/30 px-3 py-2.5 text-xs leading-relaxed text-muted-foreground">
          <SquareTerminal className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
          <div className="space-y-1">
            <p>{t("gamerule.text")}</p>
            <ul className="space-y-0.5">
              {moved.map((field) => (
                <li key={field.key}>
                  {t(`fields.${messageId(field.key)}.label`)}: <code className="font-mono text-foreground">/gamerule {field.gamerule}</code>
                </li>
              ))}
            </ul>
          </div>
        </div>
      )}
      <div className="grid gap-x-6 gap-y-5 @xl:grid-cols-2">
        {shown.map((field) => (
          <PropertyField
            key={field.key}
            field={field}
            value={valueOf(draft, saved, field.key) ?? ""}
            changed={isChanged(draft, field.key)}
            onChange={(value) => context.onChange(field.key, value)}
            managed={context.managed.has(field.key)}
            warning={context.warningFor(field.key)}
            showErrors={context.showErrors}
          >
            {context.extraFor(field.key)}
          </PropertyField>
        ))}
      </div>
    </section>
  );
}
