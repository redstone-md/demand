import type { PageProps } from "@volt/api";

import { LiveConsole } from "@/components/servers/console/live-console";

export const metadata = { title: "Console" };

/** What the server prints, live, a field to type commands into it, and the facts players need. */
export default function ServerConsolePage({ data }: PageProps<"/servers/[id]/console">) {
  const { server, egg } = data;
  return (
    <LiveConsole server={server} egg={egg} />
  );
}
