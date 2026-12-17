/** `2048` → `2 GiB`, `1536` → `1536 MiB`. */
export function formatMemory(mb: number): string {
  return mb % 1024 === 0 ? `${mb / 1024} GiB` : `${mb} MiB`;
}
