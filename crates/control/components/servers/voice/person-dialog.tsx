import { manageVoicePerson, type VoicePerson } from "@volt/api";
import { useTranslations } from "use-intl";

import type { Act } from "@/components/servers/voice/use-voice";
import { VoiceField, VoiceForm } from "@/components/servers/voice/voice-form";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";

interface PersonDialogProps {
  serverId: string;
  person: VoicePerson;
  action: "message" | "kick" | "ban";
  act: Act;
  onClose: () => void;
}

const MINUTES = ["60", "1440", "10080", "0"] as const;

/** Sends a person a message, or asks for the reason of a kick or ban. */
export function PersonDialog({ serverId, person, action, act, onClose }: PersonDialogProps) {
  const t = useTranslations("voice.person");
  const message = action === "message";
  const send = (values: FormData) =>
    act(() =>
      manageVoicePerson({
        id: serverId,
        person: person.id,
        who: person.who,
        name: person.name,
        action,
        text: String(values.get("text") ?? ""),
        minutes: Number(values.get("minutes") ?? 0),
      }),
    );
  return (
    <VoiceForm title={t(`${action}.title`, { name: person.name })} text={t(`${action}.text`)} submit={t(`${action}.submit`)} destructive={!message} onSubmit={send} onClose={onClose}>
      <VoiceField id="voice-text" label={t(`${action}.field`)}>
        <Input id="voice-text" name="text" maxLength={message ? 1000 : 80} required={message} autoComplete="off" />
      </VoiceField>
      {action === "ban" && (
        <VoiceField id="voice-minutes" label={t("time")}>
          <NativeSelect id="voice-minutes" name="minutes" defaultValue="1440">
            {MINUTES.map((minutes) => (
              <option key={minutes} value={minutes}>
                {t(`times.${minutes}`)}
              </option>
            ))}
          </NativeSelect>
        </VoiceField>
      )}
    </VoiceForm>
  );
}
