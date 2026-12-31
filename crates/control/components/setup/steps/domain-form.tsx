import { ExternalLink } from "lucide-react";
import type { FormEvent } from "react";
import { useTranslations } from "use-intl";

import { OptionSelect } from "@/components/app/option-select";
import { useConnectZone } from "@/components/domains/use-connect-zone";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

const KEYS_PAGE = "https://dash.cloudflare.com/profile/api-tokens";

/** The domains page's connect form in plain words: a key, then the domain it opens. */
export function DomainForm({ owner }: { owner: string }) {
  const t = useTranslations("setup.extras.connect");
  const { token, type, zones, zoneId, setZoneId, busy, error, verify, connect, zoneSelect } = useConnectZone(owner);
  const picking = zones !== null && zones.length > 0;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    void (picking ? connect() : verify());
  };
  return (
    <form data-part="" onSubmit={submit} className="grid gap-4">
      <p className="text-sm leading-relaxed">{t("where")}</p>
      <Button asChild variant="outline" className="h-11">
        <a href={KEYS_PAGE} target="_blank" rel="noopener noreferrer">
          {t("open")} <ExternalLink />
        </a>
      </Button>
      <div className="grid gap-2">
        <Label htmlFor="domain-key">{t("token")}</Label>
        <Input id="domain-key" type="password" autoComplete="off" required value={token} readOnly={busy !== null} onChange={(event) => type(event.target.value)} />
      </div>
      {picking && (
        <div className="grid gap-2">
          <Label htmlFor="domain-zone">{t("pick")}</Label>
          <OptionSelect ref={zoneSelect} id="domain-zone" value={zoneId} onValueChange={setZoneId} options={zones.map((zone) => ({ value: zone.id, label: zone.name }))} />
        </div>
      )}
      {(error || zones?.length === 0) && (
        <p role="alert" className="text-sm text-danger">
          {error ?? t("none")}
        </p>
      )}
      <Button type="submit" size="lg" pending={busy !== null} className="h-11">
        {t(picking ? "submit" : "check")}
      </Button>
    </form>
  );
}
