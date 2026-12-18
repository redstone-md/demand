import type { PageProps } from "@volt/api";

import { PropertiesEditor } from "@/components/servers/properties/properties-editor";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Server properties" };

/** `server.properties` of a Minecraft Java server as typed settings. */
export default function ServerPropertiesPage({ data }: PageProps<"/servers/[id]/properties">) {
  const { detail, managed } = data;
  return (
    <ServerShell server={detail.server} egg={detail.egg} tab="properties">
      <PropertiesEditor key={detail.server.id} server={detail.server} managed={managed} />
    </ServerShell>
  );
}
