import { ArrowRight } from "lucide-react";
import { useMessages, useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import { named, toInput, type DiffLine } from "../draft";
import { hexOf, readMotd } from "../motd/motd";
import { FIELDS, isSecret, messageId, optionId } from "../schema";

const MASK = "••••••";

/** A value in words: switches as on and off, choices by name, secrets masked. */
function Value({ name, value, old }: { name: string; value: string | undefined; old?: boolean }) {
  const t = useTranslations("properties");
  const { properties: messages } = useMessages();
  const field = FIELDS.get(name);
  const look = cn("min-w-0 break-words", old ? "text-muted-foreground" : "font-medium text-foreground");
  if (value === undefined || value === "") return <span className={cn(look, "italic")}>{t("diff.empty")}</span>;
  if (isSecret(name)) return <span className={look}>{MASK}</span>;
  if (field?.kind === "motd") return <Message text={value} />;
  if (field?.kind === "switch") return <span className={look}>{t(value.trim().toLowerCase() === "true" ? "values.on" : "values.off")}</span>;
  const option = optionId(named(name, value));
  if (field?.kind === "select" && option in messages.options) return <span className={look}>{t(`options.${option}`)}</span>;
  return <span className={cn(look, !field && "font-mono text-xs")}>{toInput(value)}</span>;
}

/** The message in its colours, small. */
function Message({ text }: { text: string }) {
  return (
    <span className="server-entry block min-w-0 basis-full overflow-hidden rounded-md px-2.5 py-1.5 text-xs leading-relaxed">
      {readMotd(text).lines.map((line, index) => (
        <span key={index} className={cn("block truncate", line.align === "center" && "text-center", line.align === "right" && "text-right")}>
          {line.runs.map((run, at) => (
            <span key={at} style={{ color: hexOf(run.style), fontWeight: run.style.bold ? 700 : undefined, fontStyle: run.style.italic ? "italic" : undefined }}>
              {run.text}
            </span>
          ))}
          {line.runs.length === 0 && "\u00a0"}
        </span>
      ))}
    </span>
  );
}

/** What changes, one setting a row: its name, what it was and what it becomes. */
export function ChangeList({ lines }: { lines: readonly DiffLine[] }) {
  const t = useTranslations("properties");
  return (
    <ul className="divide-y rounded-xl border bg-background/40 text-sm">
      {lines.map(({ key, kind, before, after }) => (
        <li key={key} className="grid gap-x-4 gap-y-1 px-3.5 py-2.5 sm:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
          <span className={cn("min-w-0 break-words", !FIELDS.has(key) && "font-mono text-xs leading-5")}>{FIELDS.has(key) ? t(`fields.${messageId(key)}.label`) : key}</span>
          <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
            {kind === "removed" ? (
              <span className="text-danger line-through"><Value name={key} value={before} old /></span>
            ) : (
              <>
                {kind === "changed" && (
                  <>
                    <Value name={key} value={before} old />
                    <ArrowRight className="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
                  </>
                )}
                <Value name={key} value={after} />
              </>
            )}
          </span>
        </li>
      ))}
    </ul>
  );
}
