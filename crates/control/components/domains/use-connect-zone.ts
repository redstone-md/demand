import { connectDnsZone, listDnsZones, type ZoneChoice } from "@volt/api";
import { useEffect, useRef, useState } from "react";
import { useRouter } from "volt-rs/navigation";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

export const PROVIDER = "cloudflare";

/** Connects a zone in two steps: the token is checked by listing the zones it can edit, then one is picked. */
export function useConnectZone(owner: string) {
  const actionMessage = useActionMessage();
  const router = useRouter();
  const [token, setToken] = useState("");
  const [zones, setZones] = useState<ZoneChoice[] | null>(null);
  const [zoneId, setZoneId] = useState("");
  const [busy, setBusy] = useState<"verify" | "connect" | null>(null);
  const [error, setError] = useState<string>();
  const zoneSelect = useRef<HTMLSelectElement>(null);
  // The token as typed now, so an answer for a token that was edited meanwhile is dropped.
  const current = useRef(token);
  current.current = token;
  // After the check, keyboard and screen reader users land on the picker that just appeared.
  useEffect(() => {
    if (zones && zones.length > 0) zoneSelect.current?.focus();
  }, [zones]);

  const verify = async () => {
    const sent = token;
    setBusy("verify");
    setError(undefined);
    try {
      const result = await listDnsZones({ provider: PROVIDER, token: sent });
      if (current.current !== sent) return;
      setZones(result.zones);
      setZoneId(result.zones[0]?.id ?? "");
    } catch (failure) {
      if (current.current !== sent) return;
      setZones(null);
      setError(actionMessage(failure, "token"));
    } finally {
      setBusy(null);
    }
  };

  const connect = async () => {
    setBusy("connect");
    setError(undefined);
    try {
      await connectDnsZone({ owner, provider: PROVIDER, token, zoneId });
      setToken("");
      setZones(null);
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure, "zoneId"));
    } finally {
      setBusy(null);
    }
  };
  const type = (typed: string) => {
    setToken(typed);
    setZones(null);
  };
  return { token, type, zones, zoneId, setZoneId, busy, error, verify, connect, zoneSelect };
}
