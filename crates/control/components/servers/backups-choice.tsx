import { serverDeletion, type StoredBackups } from "@volt/api";
import { Loader2 } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import { useServerText } from "@/lib/i18n/server-text";

interface BackupsChoiceProps {
  serverId: string;
  checked: boolean;
  disabled: boolean;
  onChange: (checked: boolean) => void;
}

/** In the question before a server's deletion: whether its backups go too, how much that is, or why they cannot. */
export function BackupsChoice({ serverId, checked, disabled, onChange }: BackupsChoiceProps) {
  const t = useTranslations("servers.sections.danger.backups");
  const serverText = useServerText();
  const id = useId();
  const [backups, setBackups] = useState<StoredBackups | null>();
  const [error, setError] = useState<string>();
  useEffect(() => {
    let shown = true;
    serverDeletion({ id: serverId }).then(
      (answer) => shown && setBackups(answer.backups ?? null),
      (failure) => shown && setError(failure instanceof Error ? failure.message : String(failure)),
    );
    return () => {
      shown = false;
    };
  }, [serverId]);

  if (error) return <p className="text-sm text-danger">{serverText(error)}</p>;
  if (backups === undefined) {
    return (
      <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="size-4 animate-spin motion-reduce:animate-none" aria-hidden="true" /> {t("looking")}
      </p>
    );
  }
  if (backups === null) return null;
  const known = [
    backups.snapshots != null && t("count", { count: backups.snapshots }),
    backups.bytes != null && formatBytes(backups.bytes),
  ].filter(Boolean);
  return (
    <div className="grid min-w-0 gap-2 rounded-lg border p-3 text-left">
      <div className="flex items-start gap-3">
        <Checkbox
          id={id}
          className="mt-0.5"
          checked={checked}
          disabled={disabled || backups.blocked != null}
          aria-describedby={`${id}-hint`}
          onCheckedChange={(next) => onChange(next === true)}
        />
        <div className="grid min-w-0 gap-1">
          <Label htmlFor={id} className="leading-snug">
            {t("label")}
          </Label>
          <p id={`${id}-hint`} className="text-xs leading-relaxed text-muted-foreground">
            {[t("where", { storage: backups.storage }), ...known].join(" · ")}
            <span className="block">{backups.blocked ? t(`blocked.${backups.blocked}`) : !checked && t("kept")}</span>
          </p>
        </div>
      </div>
      {checked && (
        <p role="alert" className="text-sm text-danger">
          {backups.kind === "gdrive" ? t("trash") : t("forever")}
        </p>
      )}
    </div>
  );
}
