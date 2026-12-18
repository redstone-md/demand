import { connectDnsZone, listDnsZones, type ZoneChoice } from "@volt/api";
import { Globe, Loader2, Search } from "lucide-react";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { BentoTile } from "@/components/app/bento-tile";
import { actionMessage } from "@/components/servers/files/paths";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";

const PROVIDER = "cloudflare";

/** Connects a zone in two steps: the token is checked by listing the zones it can edit, then one is picked. */
export function ConnectZoneTile() {
  const t = useTranslations("domains.connect");
  const providers = useTranslations("domains.providers");
  const router = useRouter();
  const id = useId();
  const [token, setToken] = useState("");
  const [zones, setZones] = useState<ZoneChoice[] | null>(null);
  const [zoneId, setZoneId] = useState("");
  const [busy, setBusy] = useState<"verify" | "connect" | null>(null);
  const [error, setError] = useState<string>();

  const verify = async () => {
    setBusy("verify");
    setError(undefined);
    try {
      const result = await listDnsZones({ provider: PROVIDER, token });
      setZones(result.zones);
      setZoneId(result.zones[0]?.id ?? "");
    } catch (failure) {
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
      await connectDnsZone({ provider: PROVIDER, token, zoneId });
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
          aria-describedby={`${id}-token-hint`}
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
            <NativeSelect id={`${id}-zone`} value={zoneId} onChange={(event) => setZoneId(event.target.value)}>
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
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </BentoTile>
  );
}
