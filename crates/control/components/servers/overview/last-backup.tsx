import { listServerSnapshots } from "@volt/api";
import { useEffect, useState } from "react";
import { useFormatter, useTranslations } from "use-intl";

/** When the newest backup was made; asked for after the page is shown, since the list can come from the machine. */
export function LastBackup({ serverId }: { serverId: string }) {
  const t = useTranslations("servers.overview");
  const format = useFormatter();
  /** Unix seconds; `null` when there is none, `undefined` until it is known. */
  const [time, setTime] = useState<number | null>();
  useEffect(() => {
    let left = false;
    listServerSnapshots({ id: serverId }).then(
      ({ snapshots }) => {
        if (!left && snapshots) setTime(snapshots.length > 0 ? Math.max(...snapshots.map((snapshot) => snapshot.time)) : null);
      },
      // The backups tab shows why; here the row stays a link to it.
      () => undefined,
    );
    return () => {
      left = true;
    };
  }, [serverId]);
  if (time === undefined) return "—";
  return time === null ? t("noneYet") : format.relativeTime(new Date(time * 1000), new Date());
}
