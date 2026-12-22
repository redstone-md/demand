import { uploadPlugin } from "@volt/api";
import { useCallback, useState } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { useNotify } from "@/components/servers/plugins/toasts";
import { useFileDrop } from "@/lib/gestures/use-file-drop";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const PROGRESS = "plugin-upload";

/** Uploads jars one by one with one progress toast, and the page-wide drop target that feeds it. */
export function usePluginUpload(serverId: string, maxUpload: number, onUploaded: () => void) {
  const actionMessage = useActionMessage();
  const t = useTranslations("plugins.uploads");
  const notify = useNotify();
  const [busy, setBusy] = useState(false);

  const upload = useCallback(
    async (picked: File[]) => {
      const files = picked.filter((file) => file.name.toLowerCase().endsWith(".jar"));
      if (files.length === 0) {
        if (picked.length > 0) notify({ title: t("notJar"), variant: "destructive" });
        return;
      }
      setBusy(true);
      const failed: string[] = [];
      for (const [index, file] of files.entries()) {
        notify({ id: PROGRESS, title: t("progress", { index: index + 1, total: files.length, name: file.name }), duration: 600_000 });
        if (file.size > maxUpload) {
          failed.push(t("tooLarge", { name: file.name, limit: formatBytes(maxUpload, 0) }));
          continue;
        }
        try {
          await uploadPlugin({ id: serverId, file });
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
    [maxUpload, notify, onUploaded, serverId, t],
  );

  const { dragging, drop } = useFileDrop((files) => void upload(files));

  return { upload, busy, dragging, drop };
}
