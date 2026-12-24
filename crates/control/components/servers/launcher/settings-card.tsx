import { setLauncher, type LauncherSettings, type LauncherView, type ServerView } from "@volt/api";
import { Power } from "lucide-react";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { useUnsaved } from "@/components/servers/frame/unsaved";
import { useNotify } from "@/components/servers/plugins/toasts";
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
      const { enabled, ownMods, starts } = view;
      onView(await setLauncher({ id: server.id, enabled, ownMods, starts, description: view.description, ...change }));
      return true;
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? t("turnOff.failed"), variant: "destructive" });
      return false;
    } finally {
      setPending(false);
    }
  };
  const toggle = (key: "starts" | "ownMods") => (
    <div className="flex items-center justify-between gap-4">
      <div className="grid gap-0.5">
        <Label htmlFor={`${id}-${key}`}>{t(`settings.${key}`)}</Label>
        <p id={`${id}-${key}-hint`} className="text-xs text-muted-foreground">
          {t(`settings.${key}Hint`)}
        </p>
      </div>
      <Switch id={`${id}-${key}`} checked={view[key]} disabled={pending} aria-describedby={`${id}-${key}-hint`} onCheckedChange={(on) => void save({ [key]: on })} />
    </div>
  );
  return (
    <BentoTile
      title={t("settings.title")}
      className="shrink-0"
      controls={
        <Button size="sm" variant="ghost" className="text-danger hover:text-danger" disabled={pending} onClick={() => setAsked(true)}>
          <Power /> {t("turnOff.submit")}
        </Button>
      }
    >
      {toggle("starts")}
      {view.starts && !view.wakes && (
        <p className="-mt-1 rounded-xl border bg-muted/40 px-4 py-3 text-sm">
          {t("settings.waiting")}{" "}
          <Link href={`/servers/${server.id}/settings#bridge`} className="text-link underline-offset-4 hover:underline">
            {t("settings.waitingLink")}
          </Link>
        </p>
      )}
      {toggle("ownMods")}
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
