import type { PublicAddress } from "@volt/api";

/** `host:port`, with brackets around an IPv6 address. */
export function joined(address: PublicAddress): string | null {
  if (!address.host) return null;
  const host = address.host.includes(":") && !address.host.startsWith("[") ? `[${address.host}]` : address.host;
  return `${host}:${address.port}`;
}
