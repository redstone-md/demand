import type { QuoteView } from "@volt/api";

/** US dollars in the locale's style; fractions of a cent stay visible for hourly prices. */
export function formatUsd(value: number, locale: string): string {
  const digits = value > 0 && value < 1 ? 3 : 2;
  return new Intl.NumberFormat(locale, { style: "currency", currency: "USD", minimumFractionDigits: 2, maximumFractionDigits: digits }).format(value);
}

/** A whole number in the locale's style, such as hours or days left. */
export const formatCount = (value: number, locale: string) => new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(value);

/** The cheapest quote with room for the server and the system beside it; the server picks the same. */
export function cheapest(quotes: QuoteView[], memoryMb: number, overheadMb: number): QuoteView | undefined {
  return quotes.find((quote) => quote.memoryMb >= memoryMb + overheadMb);
}
