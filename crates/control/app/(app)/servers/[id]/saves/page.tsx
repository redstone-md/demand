import type { PageProps } from "@volt/api";

import { SavesPanel } from "@/components/servers/saves/saves-panel";

export const metadata = { title: "Saves" };

/** The server's saves, which change places in seconds, and the map catalogue of Minecraft servers. */
export default function ServerSavesPage({ data }: PageProps<"/servers/[id]/saves">) {
  const { detail, maxPart } = data;
  return <SavesPanel key={detail.server.id} server={detail.server} maxPart={maxPart} />;
}
