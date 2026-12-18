/** A record Demand would create for a server, as the preview lists it. */
export interface PreviewRecord {
  /** `A/AAAA` while the address, which decides the family, is unknown. */
  type: "A" | "AAAA" | "A/AAAA" | "SRV";
  name: string;
  /** The address, or for SRV `priority weight port target`. `null` while the machine's address is unknown. */
  value: string | null;
}

/**
 * The records of `name` in `zone`, the same set the server computes: an A or AAAA record for the host, then one
 * SRV record per service of the game pointing at the host with the port.
 */
export function previewRecords(name: string, zone: string, ip: string | null, port: number, services: string[]): PreviewRecord[] {
  const host = `${name.trim().replace(/\.+$/, "").toLowerCase()}.${zone}`;
  const type = ip === null ? "A/AAAA" : ip.includes(":") ? "AAAA" : "A";
  const address: PreviewRecord = { type, name: host, value: ip };
  return [address, ...services.map((service): PreviewRecord => ({ type: "SRV", name: `${service}.${host}`, value: `0 5 ${port} ${host}` }))];
}
