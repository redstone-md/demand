import { addVoiceLayout, deleteVoiceChannel, type VoiceLooks, type VoiceRoom } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { ChannelDialog } from "@/components/servers/voice/channel-dialog";
import type { VoiceDialog } from "@/components/servers/voice/dialogs";
import { LookDialog } from "@/components/servers/voice/look-dialog";
import { PersonDialog } from "@/components/servers/voice/person-dialog";
import { KeyDialog, ServerDialog } from "@/components/servers/voice/server-dialogs";
import type { Act } from "@/components/servers/voice/use-voice";
import { VoiceForm } from "@/components/servers/voice/voice-form";

interface VoiceDialogsProps {
  serverId: string;
  room: VoiceRoom;
  looks: VoiceLooks;
  dialog: VoiceDialog | null;
  pending: boolean;
  act: Act;
  onClose: () => void;
}

/** The open dialog of the Voice tab. */
export function VoiceDialogs({ serverId, room, looks, dialog, pending, act, onClose }: VoiceDialogsProps) {
  const t = useTranslations("voice");
  const language = useLocale() === "ru" ? "ru" : "en";
  const common = { serverId, act, onClose };
  switch (dialog?.kind) {
    case "create":
      return <ChannelDialog {...common} parent={dialog.parent} divider={dialog.divider} />;
    case "edit":
      return <ChannelDialog {...common} channel={dialog.channel} divider={dialog.channel.divider != null} />;
    case "look": {
      // The room is read again after each change, and the dialog stays open to show it.
      const channel = room.channels.find((item) => item.id === dialog.channel.id) ?? dialog.channel;
      return <LookDialog {...common} channel={channel} looks={looks} pending={pending} />;
    }
    case "delete":
      return (
        <VoiceForm
          title={t("delete.title", { name: dialog.channel.divider ?? dialog.channel.name })}
          text={dialog.channel.divider == null ? t("delete.text") : undefined}
          submit={t("delete.submit")}
          destructive
          onSubmit={() => act(() => deleteVoiceChannel({ id: serverId, channel: dialog.channel.id }))}
          onClose={onClose}
        />
      );
    case "message":
    case "kick":
    case "ban":
      return <PersonDialog {...common} person={dialog.person} action={dialog.kind} />;
    case "layout":
      return <VoiceForm title={t("layout.title")} text={t("layout.text")} submit={t("layout.submit")} onSubmit={() => act(() => addVoiceLayout({ id: serverId, language }))} onClose={onClose} />;
    case "server":
      return <ServerDialog {...common} room={room} looks={looks} />;
    case "key":
      return <KeyDialog {...common} room={room} />;
    default:
      return null;
  }
}
