import { SquareTerminal } from "lucide-react";
import { useTranslations } from "use-intl";

import { isAbsent } from "../draft";
import { useEditor } from "../editor-context";
import { FIELDS, messageId } from "../schema";

/** Names the game rules that took over some of these keys in this server's version. */
export function MovedNote({ keys }: { keys: readonly string[] }) {
  const t = useTranslations("properties");
  const { saved } = useEditor();
  const moved = keys.map((key) => FIELDS.get(key)).filter((field) => field?.gamerule && isAbsent(field, saved));
  if (moved.length === 0) return null;
  return (
    <div role="note" className="flex items-start gap-2.5 rounded-xl border border-dashed px-3 py-2.5 text-xs leading-relaxed text-muted-foreground">
      <SquareTerminal className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <div className="min-w-0 space-y-1">
        <p>{t("gamerule.text", { count: moved.length })}</p>
        <p className="flex flex-wrap gap-x-4 gap-y-1">
          {moved.map((field) => field && (
            <span key={field.key}>
              {t(`fields.${messageId(field.key)}.label`)} <code className="font-mono text-foreground">/gamerule {field.gamerule}</code>
            </span>
          ))}
        </p>
      </div>
    </div>
  );
}
