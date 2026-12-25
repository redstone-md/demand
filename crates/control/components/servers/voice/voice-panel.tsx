import { liftVoiceBan, manageVoicePerson, moveVoiceChannel, type ServerView, type VoiceLooks } from "@volt/api";
import { CloudOff, LayoutList, Mic, Minus, Moon, Plus, RefreshCw } from "lucide-react";
import { useCallback, useState } from "react";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { useNotify } from "@/components/servers/plugins/toasts";
import { runLabel } from "@/components/servers/run-badge";
import { ChannelTree } from "@/components/servers/voice/channel-tree";
import type { VoiceDialog } from "@/components/servers/voice/dialogs";
import { BansTile, ServerTile } from "@/components/servers/voice/side-tiles";
import { useVoice } from "@/components/servers/voice/use-voice";
import { VoiceDialogs } from "@/components/servers/voice/voice-dialogs";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

/** The Voice tab: channels with the people in them beside the server's own settings and bans. */
export function VoicePanel({ server, looks }: { server: ServerView; looks: VoiceLooks }) {
  const t = useTranslations("voice");
  const notify = useNotify();
  const label = runLabel(server);
  const running = label === "online";
  const { room, error, loading, pending, refresh, act } = useVoice(server.id, running);
  const [dialog, setDialog] = useState<VoiceDialog | null>(null);
  const manages = server.capabilities.includes("server.console");
  const owns = server.capabilities.includes("server.settings");

  /** Runs a change made without a dialog; what went wrong shows as a toast. */
  const now = useCallback(
    async (change: () => Promise<unknown>) => {
      const failure = await act(change);
      if (failure) notify({ title: failure, variant: "destructive" });
    },
    [act, notify],
  );

  if (!running || (!room && error)) {
    const away = label === "machineOffline" || label === "noMachine";
    return (
      <Empty className="rounded-2xl border border-solid bg-card py-14">
        <EmptyHeader>
          <EmptyMedia variant="icon">{running || away ? <CloudOff /> : <Moon />}</EmptyMedia>
          <EmptyTitle>{t(running ? "offline.failed" : "offline.title")}</EmptyTitle>
          <EmptyDescription>{running ? error : t(away ? "offline.away" : "offline.text")}</EmptyDescription>
        </EmptyHeader>
        {running && (
          <EmptyContent>
            <Button variant="outline" size="sm" disabled={loading} onClick={() => void refresh()}>
              <RefreshCw className={loading ? "animate-spin motion-reduce:animate-none" : undefined} /> {t("retry")}
            </Button>
          </EmptyContent>
        )}
      </Empty>
    );
  }
  if (!room) {
    return (
      <div className="grid flex-1 place-content-center rounded-2xl border bg-card py-14">
        <CubeSpinner />
      </div>
    );
  }

  const move = (person: number, channel: number) => {
    const found = room.people.find((item) => item.id === person);
    if (found && found.channel !== channel) void now(() => manageVoicePerson({ id: server.id, person, name: found.name, action: "move", channel }));
  };
  const actions = {
    onOpen: setDialog,
    onDrop: move,
    onMove: (person: { id: number }, channel: number) => move(person.id, channel),
    onStep: (channel: { id: number }, step: "up" | "down") => void now(() => moveVoiceChannel({ id: server.id, channel: channel.id, step })),
    onGroup: owns
      ? (person: { id: number; name: string }, group: number, member: boolean) =>
          void now(() => manageVoicePerson({ id: server.id, person: person.id, name: person.name, action: member ? "join" : "leave", group }))
      : undefined,
  };
  const controls = manages && (
    <div className="flex flex-wrap items-center gap-2">
      {pending && <CubeSpinner />}
      <Button size="sm" variant="ghost" onClick={() => setDialog({ kind: "layout" })}>
        <LayoutList /> {t("add.layout")}
      </Button>
      <Button size="sm" variant="outline" onClick={() => setDialog({ kind: "create", parent: 0, divider: true })}>
        <Minus /> {t("add.divider")}
      </Button>
      <Button size="sm" onClick={() => setDialog({ kind: "create", parent: 0, divider: false })}>
        <Plus /> {t("add.channel")}
      </Button>
    </div>
  );
  return (
    <>
      <div className="grid min-h-0 flex-1 gap-3.5 @max-4xl:content-start @max-4xl:overflow-y-auto @4xl:grid-cols-[minmax(0,1fr)_20rem]">
        <BentoTile title={t("channels")} icon={Mic} controls={controls} className="@4xl:min-h-0">
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <ChannelTree room={room} actions={manages ? actions : undefined} />
        </BentoTile>
        <div className="flex min-h-0 min-w-0 flex-col gap-3.5">
          <ServerTile room={room} onOpen={owns ? setDialog : undefined} />
          {manages && <BansTile bans={room.bans} pending={pending} onLift={(ban) => void now(() => liftVoiceBan({ id: server.id, ban: ban.id }))} />}
        </div>
      </div>
      <VoiceDialogs serverId={server.id} room={room} looks={looks} dialog={dialog} pending={pending} act={act} onClose={() => setDialog(null)} />
    </>
  );
}
