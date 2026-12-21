import type { PageProps } from "@volt/api";

import { ConsolePeek } from "@/components/servers/overview/console-peek";
import { FactsCard } from "@/components/servers/overview/facts-card";
import { OverviewNotice } from "@/components/servers/overview/notice";
import { PlayersCard } from "@/components/servers/overview/players-card";
import { ServerShell } from "@/components/servers/server-shell";
import { cn } from "@/lib/utils";

export const metadata = { title: "Server" };

/** A server at a glance, in one window: where to join, who plays, what the console says, and how it is set up. */
export default function ServerOverviewPage({ data }: PageProps<"/servers/[id]">) {
  const { server, egg, machines, onDemand, library, crashes } = data;
  const console = server.capabilities.includes("server.console");
  const machine = machines.find((choice) => choice.id === server.machineId)?.name ?? "";
  return (
    <ServerShell server={server} egg={egg} tab="overview">
      <div className="flex min-h-0 flex-1 flex-col gap-3.5 @max-4xl:overflow-y-auto">
        <OverviewNotice server={server} panel={onDemand} bridge={data.bridge} crashes={crashes} machine={machine} library={library} />
        <div className={cn("grid min-h-0 flex-1 gap-3.5 @max-4xl:flex-none", console && "@4xl:grid-cols-[minmax(0,1fr)_20rem]")}>
          {console && <ConsolePeek server={server} />}
          <div className={cn("flex min-h-0 min-w-0 flex-col gap-3.5", console && "@max-4xl:order-first", !console && "@2xl:flex-row")}>
            <PlayersCard server={server} />
            <FactsCard server={server} egg={egg} machines={machines} panel={onDemand} bridge={data.bridge} library={library} crashes={crashes.crashes} />
          </div>
        </div>
      </div>
    </ServerShell>
  );
}
