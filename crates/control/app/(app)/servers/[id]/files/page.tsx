import type { PageProps } from "@volt/api";

import { FileBrowser } from "@/components/servers/files/file-browser";

export const metadata = { title: "Files" };

/** The server's data directory on its machine: browse, edit, upload, rename and delete. */
export default function ServerFilesPage({ data }: PageProps<"/servers/[id]/files">) {
  const { detail, folder, maxText, maxUpload, maxPart } = data;
  return (
    <FileBrowser
      key={detail.server.id}
      serverId={detail.server.id}
      folder={folder}
      maxText={maxText}
      maxUpload={maxUpload}
      maxPart={maxPart}
    />
  );
}
