import { useCallback, useRef, useState } from "react";

/** 32 hexadecimal digits. `crypto.randomUUID` is missing on pages without HTTPS, such as a panel in a home network. */
const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, "0")).join("");

interface PartUpload {
  /** Bytes in one part. */
  maxPart: number;
  part: (part: { upload: string; offset: number; file: Blob }) => Promise<unknown>;
  /** Drops the parts of an upload that was given up. */
  discard: (upload: string) => Promise<unknown>;
}

/** Sends a file in parts, since one request holds only a few megabytes. */
export function usePartUpload(steps: PartUpload) {
  /** Bytes sent so far; `null` while nothing is sent. */
  const [sent, setSent] = useState<number | null>(null);
  const current = useRef<string>(undefined);
  const latest = useRef(steps);
  latest.current = steps;

  /** Resolves with the upload's id, or `null` when it was stopped. */
  const send = useCallback(async (file: File, onSent?: (sent: number) => void): Promise<string | null> => {
    const { maxPart, part, discard } = latest.current;
    const upload = newId();
    current.current = upload;
    setSent(0);
    try {
      let offset = 0;
      // An empty file still has one part.
      do {
        await part({ upload, offset, file: file.slice(offset, offset + maxPart) });
        if (current.current !== upload) {
          await discard(upload).catch(() => undefined);
          return null;
        }
        offset += maxPart;
        const done = Math.min(offset, file.size);
        setSent(done);
        onSent?.(done);
      } while (offset < file.size);
      return upload;
    } catch (error) {
      await discard(upload).catch(() => undefined);
      throw error;
    } finally {
      if (current.current === upload) current.current = undefined;
      setSent(null);
    }
  }, []);

  const stop = useCallback(() => {
    current.current = undefined;
  }, []);

  return { sent, send, stop };
}
