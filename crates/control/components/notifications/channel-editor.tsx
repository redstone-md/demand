import { saveNotificationChannel, type ChannelView } from "@volt/api";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** Languages by their own names. */
const LANGUAGES = { en: "English", ru: "Русский" };

/** A channel's name, language and the events it gets. */
export function ChannelEditor({ channel, onClose }: { channel: ChannelView; onClose: () => void }) {
  const t = useTranslations("notifications");
  const cancel = useTranslations("common")("cancel");
  const router = useRouter();
  const actionMessage = useActionMessage();
  const field = useId();
  const [name, setName] = useState(channel.name);
  const [language, setLanguage] = useState(channel.language);
  const [events, setEvents] = useState(channel.events);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  const save = async () => {
    setPending(true);
    setError(undefined);
    try {
      await saveNotificationChannel({ id: channel.id, enabled: channel.enabled, name, language, events });
      onClose();
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
      setPending(false);
    }
  };

  return (
    <Dialog open onOpenChange={(next) => !next && !pending && onClose()}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("editor.title", { name: channel.name })}</DialogTitle>
          <DialogDescription>{t("editor.text")}</DialogDescription>
        </DialogHeader>
        <form
          className="grid gap-5"
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
        >
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="grid content-start gap-2">
              <Label htmlFor={`${field}-name`}>{t("editor.name")}</Label>
              <Input id={`${field}-name`} value={name} required maxLength={60} onChange={(event) => setName(event.target.value)} />
            </div>
            <div className="grid content-start gap-2">
              <Label htmlFor={`${field}-language`}>{t("editor.language")}</Label>
              <NativeSelect id={`${field}-language`} value={language} onChange={(event) => setLanguage(event.target.value)}>
                {Object.entries(LANGUAGES).map(([code, label]) => (
                  <NativeSelectOption key={code} value={code}>
                    {label}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
            </div>
          </div>
          <fieldset>
            <legend className="mb-3 text-sm font-medium">{t("editor.events")}</legend>
            <div className="grid gap-x-5 gap-y-3.5 sm:grid-cols-2">
              {events.map(({ kind, on }) => (
                <div key={kind} className="flex items-start gap-2.5">
                  <Checkbox
                    id={`${field}-${kind}`}
                    checked={on}
                    aria-describedby={`${field}-${kind}-text`}
                    className="mt-0.5"
                    onCheckedChange={(state) => setEvents(events.map((event) => (event.kind === kind ? { kind, on: state === true } : event)))}
                  />
                  <div className="min-w-0 space-y-0.5">
                    <Label htmlFor={`${field}-${kind}`} className="leading-snug">
                      {t(`kinds.${kind}.label`)}
                    </Label>
                    <p id={`${field}-${kind}-text`} className="text-xs text-muted-foreground">
                      {t(`kinds.${kind}.text`)}
                    </p>
                  </div>
                </div>
              ))}
            </div>
          </fieldset>
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose} disabled={pending}>
              {cancel}
            </Button>
            <Button type="submit" disabled={pending}>
              {pending && <CubeSpinner />}
              {t("editor.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
