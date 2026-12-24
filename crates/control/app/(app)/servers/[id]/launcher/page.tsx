import type { PageProps } from "@volt/api";

import { LauncherPanel } from "@/components/servers/launcher/launcher-panel";

export const metadata = { title: "Launcher" };

/** The server's place in the players' launcher, and who may play through it. */
export default function ServerLauncherPage({ data }: PageProps<"/servers/[id]/launcher">) {
  const { detail, launcher } = data;
  return <LauncherPanel key={detail.server.id} server={detail.server} initial={launcher} />;
}
