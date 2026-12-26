import type { VariableField } from "@volt/api";
import { Lock } from "lucide-react";
import { useTranslations } from "use-intl";

import { ValueGrid } from "@/components/app/value-grid";
import { FormSection } from "@/components/forms/form-section";
import { useWords } from "@/components/games/words";

/** Variables the game fixes, as read-only values; an admin changes them in the egg. */
export function LockedVariables({ variables }: { variables: VariableField[] }) {
  const t = useTranslations("servers.sections.locked");
  const words = useWords();
  if (variables.length === 0) return null;
  return (
    <FormSection title={t("title")} description={t("text")} icon={Lock} stacked>
      <ValueGrid values={variables.map((v) => ({ id: v.field, label: words(v.label), value: v.value }))} />
    </FormSection>
  );
}
