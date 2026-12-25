import { createVoiceKey, saveVoiceSettings, type VoiceLooks, type VoiceRoom } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { hostUrl } from "@/components/servers/voice/looks";
import { PasswordField, passwordOf } from "@/components/servers/voice/password-field";
import type { Act } from "@/components/servers/voice/use-voice";
import { VoiceField, VoiceForm } from "@/components/servers/voice/voice-form";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";

interface ServerDialogProps {
  serverId: string;
  room: VoiceRoom;
  act: Act;
  onClose: () => void;
}

/** The name, welcome, banner and password of the voice server. */
export function ServerDialog({ serverId, room, looks, act, onClose }: ServerDialogProps & { looks: VoiceLooks }) {
  const t = useTranslations("voice.server");
  const tVoice = useTranslations("voice");
  const [banner, setBanner] = useState(room.banner);
  const save = (values: FormData) =>
    act(() =>
      saveVoiceSettings({
        id: serverId,
        name: String(values.get("name") ?? ""),
        welcome: String(values.get("welcome") ?? ""),
        password: passwordOf(values),
        banner,
      }),
    );
  return (
    <VoiceForm title={t("edit")} text={t("text")} submit={tVoice("save")} onSubmit={save} onClose={onClose}>
      <VoiceField id="voice-server" label={t("name")}>
        <Input id="voice-server" name="name" maxLength={64} required autoComplete="off" defaultValue={room.name} />
      </VoiceField>
      <VoiceField id="voice-welcome" label={t("welcome")}>
        <Textarea id="voice-welcome" name="welcome" maxLength={1024} rows={2} defaultValue={room.welcome} />
      </VoiceField>
      <VoiceField id="voice-banner" label={t("banner")} hint={t("bannerHint")}>
        <Input id="voice-banner" inputMode="url" value={banner} onChange={(event) => setBanner(event.target.value)} placeholder="https://" autoComplete="off" />
        <div role="group" aria-label={t("ready")} className="grid grid-cols-6 gap-1.5">
          {looks.designs.map((name) => {
            const chosen = banner.endsWith(hostUrl(name));
            const label = tVoice(`look.designs.${name as "aurora"}`);
            return (
              <button
                key={name}
                type="button"
                title={label}
                aria-label={label}
                aria-pressed={chosen}
                onClick={() => setBanner(new URL(hostUrl(name), window.location.origin).href)}
                className={cn("overflow-hidden rounded-md border outline-none hover:ring-2 hover:ring-border focus-visible:ring-[3px] focus-visible:ring-ring/50", chosen && "ring-2 ring-link hover:ring-link")}
              >
                <img src={hostUrl(name)} alt="" loading="lazy" className="aspect-[5/2] w-full object-cover" />
              </button>
            );
          })}
        </div>
      </VoiceField>
      <PasswordField id="voice-join" label={t("password")} locked={room.locked} />
    </VoiceForm>
  );
}

/** Makes a key that puts the first person to use it into a group, and shows it once. */
export function KeyDialog({ serverId, room, act, onClose }: ServerDialogProps) {
  const t = useTranslations("voice.server");
  const tVoice = useTranslations("voice");
  const [key, setKey] = useState<string>();
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [group, setGroup] = useState(room.groups[0]?.id);
  const make = async () => {
    if (group === undefined || busy) return;
    setBusy(true);
    setError(await act(async () => setKey((await createVoiceKey({ id: serverId, group })).key)));
    setBusy(false);
  };
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t("keyTitle")}</DialogTitle>
          <DialogDescription>{t("keyText")}</DialogDescription>
        </DialogHeader>
        {key ? (
          <div className="flex min-w-0 items-center gap-2">
            <code className="min-w-0 flex-1 rounded-lg border bg-muted/40 px-3 py-2 text-sm break-all">{key}</code>
            <CopyButton text={key} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} />
          </div>
        ) : (
          <VoiceField id="voice-group" label={t("group")}>
            <NativeSelect id="voice-group" value={group} onChange={(event) => setGroup(Number(event.target.value))}>
              {room.groups.map((choice) => (
                <option key={choice.id} value={choice.id}>
                  {choice.name}
                </option>
              ))}
            </NativeSelect>
          </VoiceField>
        )}
        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {tVoice("close")}
          </Button>
          {!key && (
            <Button disabled={busy} onClick={() => void make()}>
              {busy && <CubeSpinner />}
              {t("makeKey")}
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
