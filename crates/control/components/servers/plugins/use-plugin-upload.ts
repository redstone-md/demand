import { useCallback, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { useFileUpload } from "@/components/servers/files/use-server-upload";
import { useNotify } from "@/components/servers/plugins/toasts";
import { useFileDrop } from "@/lib/gestures/use-file-drop";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const PROGRESS = "plugin-upload";

interface UploadTarget {
  serverId: string;
  /** The plugins or mods folder. */
  folder: string;
  /** What a file must end with, such as `.jar`. */
  extension: string;
  maxUpload: number;
  maxPart: number;
}

/** `Kits.CS` as `Kits.cs`: games on Linux look for the ending in lower case. */
function withExtension(file: File, extension: string): File {
  if (file.name.endsWith(extension)) return file;
  return new File([file], file.name.slice(0, -extension.length) + extension, { type: file.type, lastModified: file.lastModified });
}

/** Uploads plugins or mods one by one with one progress toast, and the page-wide drop target that feeds it. */
export function usePluginUpload({ serverId, folder, extension, maxUpload, maxPart }: UploadTarget, onUploaded: () => void) {
  const actionMessage = useActionMessage();
  const t = useTranslations("plugins.uploads");
  const notify = useNotify();
  const { sendTo } = useFileUpload(serverId, maxPart);
  const [busy, setBusy] = useState(false);

  const send = useCallback(
    async (picked: File[]) => {
      const files = picked.filter((file) => file.name.toLowerCase().endsWith(extension)).map((file) => withExtension(file, extension));
      if (files.length === 0) {
        if (picked.length > 0) notify({ title: t("notJar", { extension }), variant: "destructive" });
        return;
      }
      setBusy(true);
      const failed: string[] = [];
      for (const [index, file] of files.entries()) {
        const progress = (sent: number) => {
          const percent = file.size > 0 ? sent / file.size : 1;
          notify({ id: PROGRESS, title: t("progress", { index: index + 1, total: files.length, name: file.name, percent }), duration: 600_000 });
        };
        if (file.size > maxUpload) {
          failed.push(t("tooLarge", { name: file.name, limit: formatBytes(maxUpload, 0) }));
          continue;
        }
        try {
          progress(0);
          await sendTo(folder, file, progress);
        } catch (error) {
          failed.push(`${file.name} (${actionMessage(error) ?? ""})`);
        }
      }
      const ok = files.length - failed.length;
      notify(
        failed.length === 0
          ? { id: PROGRESS, title: t("done", { count: ok }) }
          : {
              id: PROGRESS,
              title: t("partial", { ok, failed: failed.length, names: failed.slice(0, 3).join(", ") }),
              variant: "destructive",
              duration: 10_000,
            },
      );
      setBusy(false);
      onUploaded();
    },
    [extension, folder, maxUpload, notify, onUploaded, sendTo, t],
  );

  // Files dropped during an upload wait for it: one upload at a time reaches the server.
  const queue = useRef(Promise.resolve());
  const upload = useCallback(
    (picked: File[]) => {
      queue.current = queue.current.then(() => send(picked));
      return queue.current;
    },
    [send],
  );

  const { dragging, drop } = useFileDrop((files) => void upload(files));

  return { upload, busy, dragging, drop };
}
