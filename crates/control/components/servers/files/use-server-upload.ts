import { discardUpload, finishUpload, uploadPart } from "@volt/api";
import { useCallback } from "react";

import { usePartUpload } from "@/components/forms/use-part-upload";

/** Sends a file to a hidden folder on the server's machine; what becomes of it is up to the caller. */
export const useServerUpload = (serverId: string, maxPart: number) =>
  usePartUpload({
    maxPart,
    part: (part) => uploadPart({ id: serverId, ...part }),
    discard: (upload) => discardUpload({ id: serverId, upload }),
  });

/** Sends a file into a folder of the server, in place of one of the same name. */
export function useFileUpload(serverId: string, maxPart: number) {
  const { sent, send } = useServerUpload(serverId, maxPart);

  const sendTo = useCallback(
    async (folder: string, file: File, onSent?: (sent: number) => void) => {
      const upload = await send(file, onSent);
      if (!upload) return;
      try {
        await finishUpload({ id: serverId, upload, folder, name: file.name });
      } catch (error) {
        await discardUpload({ id: serverId, upload }).catch(() => undefined);
        throw error;
      }
    },
    [send, serverId],
  );

  return { sent, sendTo };
}
