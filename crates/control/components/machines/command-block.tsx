import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";

/** A shell command in a monospace box, with a copy button beside it. */
export function CommandBlock({ command }: { command: string }) {
  const t = useTranslations("common");
  return (
    <div className="flex items-start gap-2">
      <pre className="min-w-0 flex-1 rounded-lg border bg-muted/40 px-3 py-2 font-mono text-xs leading-relaxed whitespace-pre-wrap break-all">
        <span className="text-muted-foreground select-none">$ </span>
        {command}
      </pre>
      <CopyButton text={command} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} />
    </div>
  );
}
