import type { VoiceChannel, VoiceRoom } from "@volt/api";
import { useMemo } from "react";

import { ChannelRow, type ChannelActions } from "@/components/servers/voice/channel-row";
import { PersonRow, type PersonActions } from "@/components/servers/voice/person-row";

interface ChannelTreeProps {
  room: VoiceRoom;
  /** Present when the viewer may manage channels. */
  actions?: ChannelActions;
  /** Present when the viewer may do something with people. */
  people?: PersonActions;
}

/** Channels as TeamSpeak lists them, each with its people. */
export function ChannelTree({ room, actions, people: personActions }: ChannelTreeProps) {
  const { channels, people, groups } = room;
  const depths = useMemo(() => {
    const known = new Map<number, number>([[0, -1]]);
    // A parent comes before what is inside it.
    for (const channel of channels) known.set(channel.id, (known.get(channel.parent) ?? -1) + 1);
    return known;
  }, [channels]);
  const siblings = (channel: VoiceChannel) => channels.filter((other) => other.parent === channel.parent);
  return (
    <ol className="-mr-2 grid min-h-0 flex-1 content-start gap-1.5 overflow-y-auto overscroll-contain pr-2">
      {channels.map((channel) => {
        const inside = people.filter((person) => person.channel === channel.id);
        const level = siblings(channel);
        return (
          <ChannelRow
            key={channel.id}
            channel={channel}
            count={inside.length}
            depth={depths.get(channel.id) ?? 0}
            can={{ up: level[0] !== channel, down: level.at(-1) !== channel }}
            actions={actions}
          >
            {inside.map((person) => (
              <PersonRow key={person.id} person={person} channels={channels} groups={groups} actions={personActions} />
            ))}
          </ChannelRow>
        );
      })}
    </ol>
  );
}
