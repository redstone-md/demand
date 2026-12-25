import type { PageProps } from "@volt/api";

import { Toasts } from "@/components/servers/plugins/toasts";
import { VoicePanel } from "@/components/servers/voice/voice-panel";

export const metadata = { title: "Voice" };

/** The channels of a TeamSpeak server and who is in them. */
export default function ServerVoicePage({ data }: PageProps<"/servers/[id]/voice">) {
  const { detail, looks } = data;
  return (
    <Toasts>
      <VoicePanel key={detail.server.id} server={detail.server} looks={looks} />
    </Toasts>
  );
}
