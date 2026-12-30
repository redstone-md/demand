import type { UsagePoint, UsageView } from "@volt/api";

import { formatBytes } from "@/components/machines/format";
import type { RunLabel } from "@/components/servers/run-badge";

/** From this share of its limit on, a server is about to be killed for its memory. */
const MEMORY_DANGER = 0.95;

/** Whether a server in this state has a process to measure. */
export const isMeasured = (label: RunLabel) => label === "starting" || label === "online" || label === "stopping";

/** `1.52` CPUs → `152%`, where one CPU is 100%. */
export const formatCpus = (cpus: number) => `${Math.round(cpus * 100)}%`;

/** `null` where the machine does not count it. */
export const formatRate = (bytes: number | null | undefined) => (bytes == null ? "—" : `${formatBytes(bytes)}/s`);

export function memoryIsShort(point: UsagePoint | undefined, usage: UsageView | null): boolean {
  return Boolean(point && usage?.memoryLimitBytes && point.memoryBytes / usage.memoryLimitBytes >= MEMORY_DANGER);
}

/** Three digits at most: `12.3 GiB`, but `530 MiB`. */
export const formatSize = (bytes: number) => formatBytes(bytes, bytes < 1024 ? 0 : 1).replace(/^(\d{3,})\.\d/, "$1");
