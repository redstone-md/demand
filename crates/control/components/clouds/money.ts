import type { OwnMachineView, QuoteView } from "@volt/api";

/** US dollars in the locale's style; fractions of a cent stay visible for hourly prices. */
export function formatUsd(value: number, locale: string): string {
  const digits = value > 0 && value < 1 ? 3 : 2;
  return new Intl.NumberFormat(locale, { style: "currency", currency: "USD", minimumFractionDigits: 2, maximumFractionDigits: digits }).format(value);
}

/** A whole number in the locale's style, such as hours or days left. */
export const formatCount = (value: number, locale: string) => new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(value);

/** The container limit for a server of `memoryMb`, with the JVM's headroom; mirrors `container_memory_mb` in
 * the protocol crate. */
export function containerMemoryMb(memoryMb: number): number {
  const share = (percent: number) => Math.floor((memoryMb * percent) / 100);
  const headroom = memoryMb <= 2048 ? share(15) : memoryMb <= 4096 ? Math.max(share(10), 307) : Math.max(share(5), 409);
  return memoryMb + headroom;
}

/** The own machine with the most free memory that fits, ties to the lowest id; the server picks the same. */
export function leastLoaded(own: OwnMachineView[], memoryMb: number): OwnMachineView | undefined {
  return own
    .filter((machine) => machine.freeMb >= containerMemoryMb(memoryMb))
    .sort((a, b) => b.freeMb - a.freeMb || a.machineId.localeCompare(b.machineId))[0];
}

/** The cheapest quote with room for the server and the system beside it; the server picks the same. */
export function cheapest(quotes: QuoteView[], memoryMb: number, overheadMb: number): QuoteView | undefined {
  return quotes.find((quote) => quote.memoryMb >= containerMemoryMb(memoryMb) + overheadMb);
}
