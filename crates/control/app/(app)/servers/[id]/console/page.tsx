import type { PageProps } from "@volt/api";

import { LiveConsole } from "@/components/servers/live-console";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Console" };

/** What the server prints, live, and a field to type commands into it. */
export default function ServerConsolePage({ data }: PageProps<"/servers/[id]/console">) {
  const { server, egg } = data;
  return (
    <ServerShell server={server} egg={egg} tab="console">
      <LiveConsole server={server} />
    </ServerShell>
  );
}
