import { useCallback } from "react";
import { useTranslations } from "use-intl";

import { useServerText } from "@/lib/i18n/server-text";

import type { ConsoleEntry } from "./console-buffer";

/** The stages of a wake or release as Rust words them in the console (`Stage::label`). */
const STAGES = {
  "preparing the machine": "creating_machine",
  "restoring the backup": "restoring_backup",
  "moving the world": "moving_world",
  installing: "installing",
  starting: "starting",
  online: "online",
  stopping: "stopping",
  "backing up": "backing_up",
  "deleting the machine and its disk": "deleting_machine",
  "freeing its place on your machine": "freeing_slot",
  released: "released",
} as const;

const isStage = (text: string): text is keyof typeof STAGES => text in STAGES;

/** The text of an entry as the reader sees it: the sentence of a `system` line, the plain text otherwise.
 * Search and downloads use it too, so they match what is shown. */
export function useDescribe() {
  const t = useTranslations("servers.console");
  const stages = useTranslations("servers.onDemand.stage");
  const serverText = useServerText();
  return useCallback(
    (entry: ConsoleEntry): string => {
      if (entry.kind !== "system" || !entry.event) return entry.plain;
      // The text of an idle stop is its minutes, worded into the sentence.
      if (entry.event === "idle") return t("event.idle", { actor: entry.actor ?? "", minutes: entry.plain });
      if (entry.event === "swap") return t("event.swap", { actor: entry.actor ?? "", server: entry.plain });
      if (entry.event === "wake" || entry.event === "release") {
        const [stage = "", ...detail] = entry.plain.split(": ");
        const text = isStage(stage) ? stages(STAGES[stage]) : stage;
        return [t(`event.${entry.event}`), text, serverText(detail.join(": "))].filter(Boolean).join(": ");
      }
      const sentence = t(`event.${entry.event}`, { actor: entry.actor ?? "" });
      // The agent ends a crash with the last line the game printed, which may be none.
      const detail = entry.event === "failed" ? entry.plain.replace(/:\s*$/, "") : entry.plain;
      return detail ? `${sentence}: ${detail}` : sentence;
    },
    [t, stages, serverText],
  );
}
