import type { PageProps } from "@volt/api";

import { Page } from "@/components/app/page";
import { NewServerForm } from "@/components/servers/new-server-form";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "New server" };

/** A new server for the chosen game, set up step by step in one window. */
export default function NewServerFormPage({ data }: PageProps<"/servers/new/[egg]">) {
  const { egg, owner } = data;
  return (
    <Page fill>
      <OwnerSwitcher owners={data.owners} current={owner} path={`/servers/new/${encodeURIComponent(egg.id)}`} />
      <NewServerForm
        key={owner}
        owner={owner}
        egg={egg}
        memory={data.memory}
        ports={data.ports}
        idle={data.idle}
        machines={data.machines}
        cloud={data.cloud}
      />
    </Page>
  );
}
