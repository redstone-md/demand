import type { PageProps } from "@volt/api";

import { PropertiesEditor } from "@/components/servers/properties/properties-editor";

export const metadata = { title: "Server properties" };

/** `server.properties` of a Minecraft Java server as typed settings. */
export default function ServerPropertiesPage({ data }: PageProps<"/servers/[id]/properties">) {
  const { detail, managed } = data;
  return (
    <PropertiesEditor key={detail.server.id} server={detail.server} managed={managed} />
  );
}
