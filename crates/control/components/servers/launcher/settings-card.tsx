import { setLauncher, type LauncherSettings, type LauncherView, type ServerView } from "@volt/api";
import { Power } from "lucide-react";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { useUnsaved } from "@/components/servers/frame/unsaved";
import { useNotify } from "@/components/servers/plugins/toasts";
import { OwnFiles } from "@/components/servers/launcher/own-files";
import { OptionalMods } from "@/components/servers/launcher/optional-mods";
import { ScenePicker } from "@/components/servers/launcher/scene-picker";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Textarea } from "@/components/ui/textarea";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const MAX_DESCRIPTION = 300;

interface SettingsCardProps {
  server: ServerView;
  view: LauncherView;
  onView: (view: LauncherView) => void;
}

/** What the owner chooses about the server's place in the launcher. Switches apply at once. */
export function SettingsCard({ server, view, onView }: SettingsCardProps) {
  const t = useTranslations("launcher");
  const id = useId();
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [description, setDescription] = useState(view.description);
  const [pending, setPending] = useState(false);
  const [asked, setAsked] = useState(false);
  const changed = description.trim() !== view.description;
  useUnsaved(changed);

  const save = async (change: Partial<LauncherSettings>) => {
    setPending(true);
    try {
      const { enabled, ownMods, ownResourcePacks, ownShaders, starts } = view;
      onView(await setLauncher({ id: server.id, enabled, ownMods, ownResourcePacks, ownShaders, starts, description: view.description, ...change }));
      return true;
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? t("turnOff.failed"), variant: "destructive" });
      return false;
    } finally {
      setPending(false);
    }
  };
  return (
    <BentoTile
      title={t("settings.title")}
      className="flex-1 shrink-0"
      controls={
        <Button size="sm" variant="ghost" className="text-danger hover:text-danger" disabled={pending} onClick={() => setAsked(true)}>
          <Power /> {t("turnOff.submit")}
        </Button>
      }
    >
      <div className="flex items-center justify-between gap-4">
        <div className="grid gap-0.5">
          <Label htmlFor={`${id}-starts`}>{t("settings.starts")}</Label>
          <p id={`${id}-starts-hint`} className="text-xs text-muted-foreground">
            {t("settings.startsHint")}
          </p>
        </div>
        <Switch id={`${id}-starts`} checked={view.starts} disabled={pending} aria-describedby={`${id}-starts-hint`} onCheckedChange={(starts) => void save({ starts })} />
      </div>
      {view.starts && !view.wakes && (
        <p className="-mt-1 rounded-xl border bg-muted/40 px-4 py-3 text-sm">
          {t("settings.waiting")}{" "}
          <Link href={`/servers/${server.id}/settings#bridge`} className="text-link underline-offset-4 hover:underline">
            {t("settings.waitingLink")}
          </Link>
        </p>
      )}
      <ScenePicker view={view} disabled={pending} onPick={(scene) => void save({ scene })} />
      {(view.files?.mods ?? 0) > 0 && <OptionalMods serverId={server.id} count={view.files?.optional ?? 0} onView={onView} />}
      <OwnFiles view={view} disabled={pending} onChange={(change) => void save(change)} />
      <form
        className="grid gap-2"
        onSubmit={async (event) => {
          event.preventDefault();
          if (await save({ description: description.trim() })) notify({ title: t("settings.saved") });
        }}
      >
        <Label htmlFor={`${id}-description`}>{t("settings.description")}</Label>
        <Textarea
          id={`${id}-description`}
          value={description}
          maxLength={MAX_DESCRIPTION}
          onChange={(event) => setDescription(event.target.value)}
          aria-describedby={`${id}-description-hint`}
        />
        <div className="flex min-h-8 items-center justify-between gap-3">
          <p id={`${id}-description-hint`} className="text-xs text-muted-foreground">
            {t("settings.descriptionHint")}
          </p>
          {changed && (
            <Button type="submit" size="sm" disabled={pending}>
              {t("settings.save")}
            </Button>
          )}
        </div>
      </form>
      <ConfirmDialog
        open={asked}
        title={t("turnOff.title")}
        text={t("turnOff.text")}
        confirm={t("turnOff.submit")}
        cancel={t("confirm.cancel")}
        pending={pending}
        destructive
        onClose={() => setAsked(false)}
        onConfirm={async () => {
          if (await save({ enabled: false })) setAsked(false);
        }}
      />
    </BentoTile>
  );
}
