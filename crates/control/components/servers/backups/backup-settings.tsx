import { saveServerBackups, type BackupSettingsView, type TargetView } from "@volt/api";
import { Settings2 } from "lucide-react";
import { useId } from "react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";

interface BackupSettingsProps {
  serverId: string;
  settings: BackupSettingsView;
  targets: TargetView[];
  maxKeep: number;
  /** The machine's agent is too old to back up after a crash. */
  crashOutdated: boolean;
}

/** Where the server's snapshots go, how many stay, and whether each stop takes one. */
export function BackupSettings({ serverId, settings, targets, maxKeep, crashOutdated }: BackupSettingsProps) {
  const t = useTranslations("storage.backups.settings");
  const switchId = useId();
  const options = [{ value: "", label: t("off") }, ...targets.map((target) => ({ value: target.id, label: target.name }))];
  return (
    <ActionForm
      action={saveServerBackups}
      submit={t("save")}
      card
      hidden={{ id: serverId }}
      groups={[{ id: "backups", title: t("title"), description: t("text"), icon: Settings2, columns: 2, fields: [
        { name: "targetId", label: t("target"), options, defaultValue: settings.targetId, required: false },
        {
          name: "keepSnapshots",
          label: t("keep"),
          hint: t("keepHint"),
          type: "number",
          min: 1,
          max: maxKeep,
          defaultValue: String(settings.keepSnapshots),
        },
      ] }]}
    >
      <div className="flex items-start justify-between gap-4">
        <div className="grid gap-1">
          <Label htmlFor={switchId}>{t("afterStop")}</Label>
          <p id={`${switchId}-hint`} className="text-xs leading-relaxed text-muted-foreground">
            {t("afterStopHint")}
          </p>
        </div>
        <Switch id={switchId} aria-describedby={`${switchId}-hint`} name="afterStop" defaultChecked={settings.afterStop} />
      </div>
      {crashOutdated && <p className="text-xs text-muted-foreground">{t("crashOutdated")}</p>}
    </ActionForm>
  );
}
