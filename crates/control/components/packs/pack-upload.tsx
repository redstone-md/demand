import { discardPackUpload, finishPackUpload, uploadPackPart } from "@volt/api";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { FileDrop } from "@/components/forms/file-drop";
import { usePartUpload } from "@/components/forms/use-part-upload";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** Below what the panel takes in one request, and small enough to show progress on a slow line. */
const PART = 4 << 20;
const ENDING = "mrpack";

/** Takes an .mrpack and sends it at once; `onDone` gets its id once the panel has checked it. */
export function PackUpload({ onDone }: { onDone: (id: string) => void | Promise<void> }) {
  const t = useTranslations("packs.upload");
  const actionMessage = useActionMessage();
  const { sent, send, stop } = usePartUpload({ maxPart: PART, part: uploadPackPart, discard: (upload) => discardPackUpload({ upload }) });
  const [file, setFile] = useState<File | null>(null);
  const [working, setWorking] = useState(false);
  const [error, setError] = useState<string>();
  const closed = useRef(false);
  // A dialog that closes ends the upload, and what the panel answers later no longer counts.
  useEffect(() => {
    closed.current = false;
    return () => {
      closed.current = true;
      stop();
    };
  }, [stop]);

  const take = async (next: File) => {
    if (!next.name.toLowerCase().endsWith(`.${ENDING}`)) {
      setError(t("wrong"));
      return;
    }
    setFile(next);
    setError(undefined);
    try {
      const upload = await send(next);
      if (!upload) return;
      setWorking(true);
      const { version } = await finishPackUpload({ upload });
      if (!closed.current) await onDone(version);
    } catch (failure) {
      setFile(null);
      setError(actionMessage(failure));
    } finally {
      setWorking(false);
    }
  };
  return (
    <div className="grid min-w-0 gap-3">
      <FileDrop ending={ENDING} file={file} onPick={(next) => void take(next)} sent={sent} working={working} />
      {working && (
        <p role="status" className="text-sm text-muted-foreground">
          {t("checking")}
        </p>
      )}
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </div>
  );
}
