import type { OwnerChoice } from "@volt/api";
import { Globe, Search } from "lucide-react";
import { useId, useState } from "react";
import { useTranslations } from "use-intl";

import { OptionSelect } from "@/components/app/option-select";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { BentoTile } from "@/components/app/bento-tile";
import { PROVIDER, useConnectZone } from "@/components/domains/use-connect-zone";
import { OwnerSelect } from "@/components/team/owners";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

/** Connects a zone. `owners` are the accounts the zone can go to, the viewer's first. */
export function ConnectZoneTile({ owners }: { owners: OwnerChoice[] }) {
  const t = useTranslations("domains.connect");
  const providers = useTranslations("domains.providers");
  const id = useId();
  const [owner, setOwner] = useState(owners[0]?.id ?? "");
  const { token, type, zones, zoneId, setZoneId, busy, error, verify, connect, zoneSelect } = useConnectZone(owner);
  const errorId = `${id}-error`;

  return (
    <BentoTile title={t("title")} icon={Globe}>
      <OwnerSelect owners={owners} value={owner} onChange={setOwner} />
      <div className="grid gap-2">
        <Label htmlFor={`${id}-provider`}>{t("provider")}</Label>
        <OptionSelect id={`${id}-provider`} value={PROVIDER} disabled options={[{ value: PROVIDER, label: providers("cloudflare") }]} />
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
          onChange={(event) => type(event.target.value)}
        />
        <p id={`${id}-token-hint`} className="text-xs leading-relaxed text-muted-foreground">
          {t("tokenHint")}
        </p>
      </div>
      {zones === null ? (
        <Button variant="outline" onClick={verify} disabled={!token.trim() || busy !== null}>
          {busy === "verify" ? <CubeSpinner /> : <Search />}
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
            <OptionSelect
              ref={zoneSelect}
              id={`${id}-zone`}
              value={zoneId}
              aria-invalid={error ? true : undefined}
              aria-describedby={error ? errorId : undefined}
              onValueChange={setZoneId}
              options={zones.map((zone) => ({ value: zone.id, label: zone.name }))}
            />
          </div>
          <Button onClick={connect} disabled={!zoneId || busy !== null}>
            {busy === "connect" && <CubeSpinner />}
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
