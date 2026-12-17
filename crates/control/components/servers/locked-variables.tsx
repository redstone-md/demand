import type { VariableField } from "@volt/api";
import { Lock } from "lucide-react";
import { useTranslations } from "use-intl";

import { FormSection } from "@/components/forms/form-section";

/** Variables the game fixes, as read-only values; an admin changes them in the egg. */
export function LockedVariables({ variables }: { variables: VariableField[] }) {
  const t = useTranslations("servers.sections.locked");
  if (variables.length === 0) return null;
  return (
    <FormSection title={t("title")} description={t("text")} icon={Lock}>
      <dl className="grid gap-3 sm:grid-cols-2">
        {variables.map((variable) => (
          <div key={variable.field} className="min-w-0 rounded-lg border bg-muted/40 px-3 py-2">
            <dt className="truncate text-xs text-muted-foreground">{variable.name}</dt>
            <dd className="truncate font-mono text-sm" title={variable.value}>
              {variable.value || "—"}
            </dd>
          </div>
        ))}
      </dl>
    </FormSection>
  );
}
