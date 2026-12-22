import { connectDnsZone, listDnsZones, type OwnerChoice, type ZoneChoice } from "@volt/api";
import { Globe, Loader2, Search } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { BentoTile } from "@/components/app/bento-tile";
import { OwnerSelect } from "@/components/team/owners";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const PROVIDER = "cloudflare";

/** Connects a zone in two steps: the token is checked by listing the zones it can edit, then one is picked.
 * `owners` are the accounts the zone can go to, the viewer's first. */
export function ConnectZoneTile({ owners }: { owners: OwnerChoice[] }) {
  const actionMessage = useActionMessage();
  const t = useTranslations("domains.connect");
  const providers = useTranslations("domains.providers");
  const router = useRouter();
  const id = useId();
  const [token, setToken] = useState("");
  const [zones, setZones] = useState<ZoneChoice[] | null>(null);
  const [zoneId, setZoneId] = useState("");
  const [owner, setOwner] = useState(owners[0]?.id ?? "");
  const [busy, setBusy] = useState<"verify" | "connect" | null>(null);
  const [error, setError] = useState<string>();
  const zoneSelect = useRef<HTMLSelectElement>(null);
  // The token as typed now, so an answer for a token that was edited meanwhile is dropped.
  const current = useRef(token);
  current.current = token;
  const errorId = `${id}-error`;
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

  return (
    <BentoTile title={t("title")} icon={Globe}>
      <OwnerSelect owners={owners} value={owner} onChange={setOwner} />
      <div className="grid gap-2">
        <Label htmlFor={`${id}-provider`}>{t("provider")}</Label>
        <NativeSelect id={`${id}-provider`} value={PROVIDER} disabled>
          <NativeSelectOption value={PROVIDER}>{providers("cloudflare")}</NativeSelectOption>
        </NativeSelect>
        <p className="text-xs text-muted-foreground">{t("planned")}</p>
      </div>
      <div className="grid gap-2">
        <Label htmlFor={`${id}-token`}>{t("token")}</Label>
        <Input
          id={`${id}-token`}
          type="password"
          autoComplete="off"
          value={token}
          readOnly={busy !== null}
          aria-invalid={error && zones === null ? true : undefined}
          aria-describedby={[`${id}-token-hint`, error && zones === null ? errorId : ""].filter(Boolean).join(" ")}
          onChange={(event) => {
            setToken(event.target.value);
            setZones(null);
          }}
        />
        <p id={`${id}-token-hint`} className="text-xs leading-relaxed text-muted-foreground">
          {t("tokenHint")}
        </p>
      </div>
      {zones === null ? (
        <Button variant="outline" onClick={verify} disabled={!token.trim() || busy !== null}>
          {busy === "verify" ? <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" /> : <Search />}
          {busy === "verify" ? t("verifying") : t("verify")}
        </Button>
      ) : zones.length === 0 ? (
        <p role="status" className="text-sm text-muted-foreground">
          {t("noZones")}
        </p>
      ) : (
        <>
          <div className="grid gap-2">
            <Label htmlFor={`${id}-zone`}>{t("zone")}</Label>
            <NativeSelect
              ref={zoneSelect}
              id={`${id}-zone`}
              value={zoneId}
              aria-invalid={error ? true : undefined}
              aria-describedby={error ? errorId : undefined}
              onChange={(event) => setZoneId(event.target.value)}
            >
              {zones.map((zone) => (
                <NativeSelectOption key={zone.id} value={zone.id}>
                  {zone.name}
                </NativeSelectOption>
              ))}
            </NativeSelect>
          </div>
          <Button onClick={connect} disabled={!zoneId || busy !== null}>
            {busy === "connect" && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
            {busy === "connect" ? t("connecting") : t("submit")}
          </Button>
        </>
      )}
      {error && (
        <p id={errorId} role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </BentoTile>
  );
}
