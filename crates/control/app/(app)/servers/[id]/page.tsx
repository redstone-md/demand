import type { PageProps } from "@volt/api";

import { ConsolePeek } from "@/components/servers/overview/console-peek";
import { FactsCard } from "@/components/servers/overview/facts-card";
import { OverviewNotice } from "@/components/servers/overview/notice";
import { PlayersCard } from "@/components/servers/overview/players-card";
import { AsideNotice, ResumeNotice } from "@/components/servers/overview/safety-notice";
import { UsageStrip } from "@/components/servers/usage/usage-strip";
import { cn } from "@/lib/utils";

export const metadata = { title: "Server" };

/** A server at a glance, in one window: where to join, who plays, what it uses, what the console says, and how it is set up. */
export default function ServerOverviewPage({ data }: PageProps<"/servers/[id]">) {
  const { server, egg, machines, onDemand, room, crashes, safety } = data;
  const console = server.capabilities.includes("server.console");
  const machine = machines.find((choice) => choice.id === server.machineId)?.name ?? "";
  const waking = onDemand.activity && !onDemand.activity.finishedAt && !onDemand.activity.error;
  const resumes = Boolean(safety.offer) && !waking && server.capabilities.includes("server.settings") && server.capabilities.includes("server.power");
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3.5 @max-4xl:overflow-y-auto">
      {resumes ? (
        <ResumeNotice server={server} panel={safety} />
      ) : (
        safety.asides.map((files) => <AsideNotice key={files.machineId} server={server} files={files} />)
      )}
      {!resumes && <OverviewNotice server={server} panel={onDemand} bridge={data.bridge} crashes={crashes} machine={machine} room={room} />}
      <UsageStrip server={server} machine={machine} />
      <div className={cn("grid min-h-0 flex-1 gap-3.5 @max-4xl:flex-none", console && "@4xl:grid-cols-[minmax(0,1fr)_20rem]")}>
        {console && <ConsolePeek server={server} />}
        <div className={cn("flex min-h-0 min-w-0 flex-col gap-3.5", console && "@max-4xl:order-first", !console && "@2xl:flex-row")}>
          <PlayersCard server={server} voice={egg?.voice ?? false} />
          <FactsCard server={server} egg={egg} machines={machines} panel={onDemand} bridge={data.bridge} room={room} crashes={crashes.crashes} />
        </div>
      </div>
    </div>
  );
}
