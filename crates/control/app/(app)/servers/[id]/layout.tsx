import type { EggForm, ServerView } from "@volt/api";
import type { LayoutProps } from "volt-rs";
import { useData } from "volt-rs/navigation";

import { ServerFrame } from "@/components/servers/frame/server-frame";

interface TabData {
  server?: ServerView;
  egg?: EggForm | null;
  detail?: { server: ServerView; egg?: EggForm | null };
}

/** The frame around a server's tabs. Every tab's loader returns the server, itself or inside `detail`. */
export default function ServerLayout({ children }: LayoutProps) {
  const data = useData<TabData | undefined>();
  const server = data?.server ?? data?.detail?.server;
  if (!server) return children;
  return (
    <ServerFrame server={server} egg={data?.server ? data.egg : data?.detail?.egg}>
      {children}
    </ServerFrame>
  );
}
