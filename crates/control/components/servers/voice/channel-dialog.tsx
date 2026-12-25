import { saveVoiceChannel, type VoiceChannel } from "@volt/api";
import { useTranslations } from "use-intl";

import { PasswordField, passwordOf } from "@/components/servers/voice/password-field";
import type { Act } from "@/components/servers/voice/use-voice";
import { VoiceField, VoiceForm } from "@/components/servers/voice/voice-form";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";

interface ChannelDialogProps {
  serverId: string;
  /** The channel to change; without one the dialog adds a channel. */
  channel?: VoiceChannel;
  /** The channel a new one goes inside; 0 for the top. */
  parent?: number;
  divider: boolean;
  act: Act;
  onClose: () => void;
}

/** Adds or changes a channel, or a heading between channels. */
export function ChannelDialog({ serverId, channel, parent = 0, divider, act, onClose }: ChannelDialogProps) {
  const t = useTranslations("voice.edit");
  const tVoice = useTranslations("voice");
  const title = divider ? t(channel ? "changeDivider" : "createDivider") : t(channel ? "change" : "create");
  const save = (values: FormData) =>
    act(() =>
      saveVoiceChannel({
        id: serverId,
        channel: channel?.id,
        parent,
        divider,
        name: String(values.get("name") ?? ""),
        topic: String(values.get("topic") ?? ""),
        limit: Number(values.get("limit")) || null,
        password: passwordOf(values),
        music: values.has("music"),
      }),
    );
  return (
    <VoiceForm title={title} text={t(divider ? "dividerText" : "text")} submit={tVoice(channel ? "save" : "add.channel")} onSubmit={save} onClose={onClose}>
      <VoiceField id="voice-name" label={t("name")}>
        <Input id="voice-name" name="name" maxLength={divider ? 28 : 40} autoComplete="off" required={!divider} defaultValue={divider ? (channel?.divider ?? "") : channel?.name} />
      </VoiceField>
      {!divider && (
        <>
          <VoiceField id="voice-topic" label={t("topic")} hint={t("topicHint")}>
            <Input id="voice-topic" name="topic" maxLength={255} autoComplete="off" defaultValue={channel?.topic} />
          </VoiceField>
          <div className="grid gap-5 sm:grid-cols-2">
            <VoiceField id="voice-limit" label={t("limit")} hint={t("limitHint")}>
              <Input id="voice-limit" name="limit" type="number" inputMode="numeric" min={1} max={1024} defaultValue={channel?.limit ?? ""} />
            </VoiceField>
            <PasswordField id="voice-password" label={t("password")} locked={channel?.locked ?? false} />
          </div>
          <div className="flex items-center justify-between gap-4 rounded-xl border p-3.5">
            <div className="grid gap-1">
              <Label htmlFor="voice-music">{t("music")}</Label>
              <p className="text-xs text-muted-foreground">{t("musicHint")}</p>
            </div>
            <Switch id="voice-music" name="music" defaultChecked={channel?.music} />
          </div>
        </>
      )}
    </VoiceForm>
  );
}
