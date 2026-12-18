import { serverBackupPassword } from "@volt/api";
import { Eye } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { Button } from "@/components/ui/button";

/** Shows the repository password on request, so the owner can restore with restic or rustic directly. */
export function PasswordReveal({ serverId }: { serverId: string }) {
  const t = useTranslations("storage.backups.password");
  const copy = useTranslations("common");
  const [password, setPassword] = useState<string>();
  const [error, setError] = useState<string>();
  const reveal = async () => {
    try {
      setPassword((await serverBackupPassword({ id: serverId })).password);
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    }
  };
  return (
    <div className="grid gap-3">
      <div className="grid gap-1">
        <h3 className="text-sm font-medium">{t("title")}</h3>
        <p className="text-xs leading-relaxed text-muted-foreground">{t("text")}</p>
      </div>
      {password ? (
        <div className="flex items-center gap-2 rounded-lg border bg-muted/30 px-3 py-2">
          <code className="min-w-0 flex-1 font-mono text-xs break-all">{password}</code>
          <CopyButton text={password} label={copy("copy")} copiedLabel={copy("copied")} failedLabel={copy("copyFailed")} />
        </div>
      ) : (
        <Button variant="outline" size="sm" className="justify-self-start" onClick={reveal}>
          <Eye /> {t("show")}
        </Button>
      )}
      {error && <p className="text-sm text-danger">{error}</p>}
    </div>
  );
}
