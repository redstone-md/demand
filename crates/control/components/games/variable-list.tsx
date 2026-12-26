import type { EggVariable } from "@volt/api";
import { EyeOff, Lock } from "lucide-react";
import { useTranslations } from "use-intl";

import { useWords } from "@/components/games/words";

/** An egg's variables: name, environment name, meaning, default and rules, with marks for locked and hidden ones. */
export function VariableList({ variables }: { variables: EggVariable[] }) {
  const t = useTranslations("games.detail");
  const words = useWords();
  return (
    <ul className="divide-y">
      {variables.map((variable) => (
        <li key={variable.env} className="grid gap-2 py-3.5 first:pt-0 last:pb-0 @xl:grid-cols-[minmax(0,1fr)_minmax(0,14rem)]">
          <div className="min-w-0 space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <span className="font-medium">{words(variable.label)}</span>
              <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">{variable.env}</code>
              {!variable.editable && (
                <span title={t("locked")}>
                  <Lock className="size-3.5 text-muted-foreground" aria-hidden="true" />
                  <span className="sr-only">{t("locked")}</span>
                </span>
              )}
              {!variable.viewable && (
                <span title={t("hidden")}>
                  <EyeOff className="size-3.5 text-muted-foreground" aria-hidden="true" />
                  <span className="sr-only">{t("hidden")}</span>
                </span>
              )}
            </div>
            {variable.hint && <p className="text-sm leading-relaxed text-muted-foreground">{words(variable.hint)}</p>}
            {variable.rules.length > 0 && (
              <p className="flex flex-wrap gap-1">
                {variable.rules.map((rule) => (
                  <code key={rule} className="max-w-full truncate rounded border px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground">
                    {rule}
                  </code>
                ))}
              </p>
            )}
          </div>
          <div className="min-w-0 @xl:text-right">
            <span className="text-xs text-muted-foreground">{t("default")}</span>
            <p className="truncate font-mono text-sm" title={variable.default}>
              {variable.default || "—"}
            </p>
          </div>
        </li>
      ))}
    </ul>
  );
}
