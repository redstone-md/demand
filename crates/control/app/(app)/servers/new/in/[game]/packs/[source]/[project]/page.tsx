import type { PageProps } from "@volt/api";

import { Page } from "@/components/app/page";
import { NewPackServer } from "@/components/packs/new-pack-server";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "New server" };

/** A server from a pack: its name, memory and place; the pack decides the rest. */
export default function NewPackServerPage({ data }: PageProps<"/servers/new/in/[game]/packs/[source]/[project]">) {
  const { owner, source, project, version } = data;
  const path = `/servers/new/in/${data.game.id}/packs/${source}/${encodeURIComponent(project)}${version ? `?version=${encodeURIComponent(version)}` : ""}`;
  return (
    <Page fill>
      <OwnerSwitcher owners={data.owners} current={owner} path={path} />
      <NewPackServer key={`${owner}:${project}`} page={data} />
    </Page>
  );
}
