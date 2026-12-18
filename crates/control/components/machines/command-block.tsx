import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";

/** A shell command in a monospace box, with a copy button beside it. `label` names the button when a page shows
 * several commands, so each one is told apart by screen readers and voice control. */
export function CommandBlock({ command, label }: { command: string; label?: string }) {
  const t = useTranslations("common");
  return (
    <div className="flex items-start gap-2">
      <pre className="min-w-0 flex-1 rounded-lg border bg-muted/40 px-3 py-2 font-mono text-xs leading-relaxed whitespace-pre-wrap break-all">
        <span className="text-muted-foreground select-none">$ </span>
        {command}
      </pre>
      <CopyButton text={command} label={label ?? t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} />
    </div>
  );
}
