import type { EggForm, MemoryLimits } from "@volt/api";

/** `2048` → `2 GiB`, `1536` → `1536 MiB`. */
export function formatMemory(mb: number): string {
  return mb % 1024 === 0 ? `${mb / 1024} GiB` : `${mb} MiB`;
}

/** The memory a new server of the game starts with, within the instance's bounds. */
export function suggestedMemory(egg: EggForm, limits: MemoryLimits): number {
  return Math.min(limits.max, Math.max(limits.min, egg.memory ?? limits.default));
}
