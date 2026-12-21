import type { Market, OfferView, OwnMachineView, QuoteView } from "@volt/api";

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

/** The own machine that suits a server best: with room beside every server placed there, else beside those that
 * run now; the server picks the same. */
export function bestOwn(own: OwnMachineView[], memoryMb: number): OwnMachineView | undefined {
  const mostFree = (free: (machine: OwnMachineView) => number) =>
    own
      .filter((machine) => free(machine) >= containerMemoryMb(memoryMb))
      .sort((a, b) => free(b) - free(a) || a.machineId.localeCompare(b.machineId))[0];
  return mostFree((machine) => machine.freeMb) ?? mostFree((machine) => machine.freeNowMb);
}

/** What a machine type costs per hour bought this way; nothing while its spot price is not known. */
export const perHour = (offer: OfferView | QuoteView, market: Market) => (market === "spot" ? offer.spotPerHour : offer.runningPerHour);

/** The cheapest quote with room for the server and the system beside it; the server picks the same. */
export function cheapest(quotes: QuoteView[], memoryMb: number, overheadMb: number, market: Market): QuoteView | undefined {
  // An unknown spot price counts as on-demand, as on the server.
  const price = (quote: QuoteView) => perHour(quote, market) ?? quote.runningPerHour;
  return quotes
    .filter((quote) => quote.memoryMb >= containerMemoryMb(memoryMb) + overheadMb)
    .reduce<QuoteView | undefined>((best, quote) => (best && price(best) <= price(quote) ? best : quote), undefined);
}
