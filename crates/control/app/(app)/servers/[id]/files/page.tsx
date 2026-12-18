import type { PageProps } from "@volt/api";

import { FileBrowser } from "@/components/servers/files/file-browser";
import { ServerShell } from "@/components/servers/server-shell";

export const metadata = { title: "Files" };

/** The server's data directory on its machine: browse, edit, upload, rename and delete. */
export default function ServerFilesPage({ data }: PageProps<"/servers/[id]/files">) {
  const { detail, folder, maxText, maxUpload } = data;
  return (
    <ServerShell server={detail.server} egg={detail.egg} tab="files">
      <FileBrowser key={detail.server.id} serverId={detail.server.id} folder={folder} maxText={maxText} maxUpload={maxUpload} />
    </ServerShell>
  );
}
