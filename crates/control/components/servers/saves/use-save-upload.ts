import { discardSaveUpload, uploadSavePart } from "@volt/api";
import { useCallback, useRef, useState } from "react";

/** 32 hexadecimal digits. `crypto.randomUUID` is missing on pages without HTTPS, such as a panel in a home network. */
const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, "0")).join("");

/** Sends a file in parts, since one request holds only a few megabytes. */
export function useSaveUpload(serverId: string, maxPart: number) {
  /** Bytes sent so far; `null` while nothing is sent. */
  const [sent, setSent] = useState<number | null>(null);
  const current = useRef<string>(undefined);

  /** Resolves with the upload's id, or `null` when it was stopped. */
  const send = useCallback(
    async (file: File): Promise<string | null> => {
      const upload = newId();
      current.current = upload;
      setSent(0);
      try {
        for (let offset = 0; offset < file.size; offset += maxPart) {
          await uploadSavePart({ id: serverId, upload, offset, file: file.slice(offset, offset + maxPart) });
          if (current.current !== upload) {
            await discardSaveUpload({ id: serverId, upload }).catch(() => undefined);
            return null;
          }
          setSent(Math.min(offset + maxPart, file.size));
        }
        return upload;
      } catch (error) {
        await discardSaveUpload({ id: serverId, upload }).catch(() => undefined);
        throw error;
      } finally {
        if (current.current === upload) current.current = undefined;
        setSent(null);
      }
    },
    [serverId, maxPart],
  );

  const stop = useCallback(() => {
    current.current = undefined;
  }, []);

  return { sent, send, stop };
}
