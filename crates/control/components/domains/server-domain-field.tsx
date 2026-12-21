import { removeServerDomain, saveServerDomain, type DomainPanel, type DomainStatus } from "@volt/api";
import { Globe, Loader2, Trash2 } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useRouter } from "volt-rs/navigation";

import { TileEmpty } from "@/components/app/bento-tile";
import { previewRecords } from "@/components/domains/records";
import { FormSection } from "@/components/forms/form-section";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { cn } from "@/lib/utils";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const TONES: Record<DomainStatus, string> = {
  applied: "border-primary/40 text-link",
  pending: "text-muted-foreground",
  error: "border-destructive/50 text-danger",
};

/** The Domain field of a server's settings: a zone and a name, the records they make, and whether they are applied. */
export function ServerDomainField({ serverId, panel }: { serverId: string; panel: DomainPanel }) {
  const actionMessage = useActionMessage();
  const t = useTranslations("domains.field");
  const router = useRouter();
  const id = useId();
  const current = panel.current;
  const [zoneId, setZoneId] = useState(current?.zoneId ?? panel.zones[0]?.id ?? "");
  const [name, setName] = useState(current?.name ?? "");
  const [busy, setBusy] = useState<"save" | "remove" | null>(null);
  const serverText = useServerText();
  const [error, setError] = useState<{ text?: string; name: boolean }>();
  const errorId = `${id}-error`;
  // Zones can arrive or go after a refresh; a picked zone that is gone falls back to a listed one, and the typed name
  // stays as it is.
  useEffect(() => {
    if (panel.zones.some((choice) => choice.id === zoneId)) return;
    const saved = panel.zones.find((choice) => choice.id === current?.zoneId);
    setZoneId(saved?.id ?? panel.zones[0]?.id ?? "");
  }, [panel.zones, zoneId, current?.zoneId]);
  const zone = panel.zones.find((choice) => choice.id === zoneId);
  const address = { ip: panel.ip ?? null, publishable: panel.publishable };
  const records = zone && name.trim() ? previewRecords(name, zone.name, address, panel.port, panel.services) : [];
  const unreachable = address.ip !== null && !address.publishable;

  const run = async (kind: "save" | "remove") => {
    setBusy(kind);
    setError(undefined);
    try {
      if (kind === "save") await saveServerDomain({ id: serverId, zoneId, name });
      else await removeServerDomain({ id: serverId });
      router.refresh();
    } catch (failure) {
      const fields = (failure as { fieldErrors?: Record<string, string[]> } | null)?.fieldErrors;
      setError({ text: actionMessage(failure, "name"), name: Boolean(fields?.name?.length) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <FormSection title={t("title")} description={t("lead")} icon={Globe}>
      {panel.zones.length === 0 ? (
        <TileEmpty>
          {t("noZones")}{" "}
          <Link href="/domains" className="text-link underline-offset-4 hover:underline">
            {t("openDomains")}
          </Link>
        </TileEmpty>
      ) : (
        <div className="grid gap-4">
          <div className="grid gap-4 @xl:grid-cols-2">
            <div className="grid gap-2">
              <Label htmlFor={`${id}-name`}>{t("name")}</Label>
              <Input
                id={`${id}-name`}
                value={name}
                autoComplete="off"
                spellCheck={false}
                aria-describedby={[`${id}-name-hint`, error?.name ? errorId : ""].filter(Boolean).join(" ")}
                aria-invalid={error?.name ? true : undefined}
                onChange={(event) => setName(event.target.value)}
              />
              <p id={`${id}-name-hint`} className="text-xs text-muted-foreground">
                {t("nameHint")}
              </p>
            </div>
            <div className="grid content-start gap-2">
              <Label htmlFor={`${id}-zone`}>{t("zone")}</Label>
              <NativeSelect id={`${id}-zone`} value={zoneId} onChange={(event) => setZoneId(event.target.value)}>
                {panel.zones.map((choice) => (
                  <NativeSelectOption key={choice.id} value={choice.id}>
                    {choice.name}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
            </div>
          </div>
          {records.length > 0 && (
            <div className="grid gap-2">
              <p className="text-sm font-medium">{t("preview")}</p>
              <ul className="grid gap-1 rounded-lg border bg-muted/40 p-3 font-mono text-xs">
                {records.map((record) => (
                  <li key={record.name + record.type} className="flex flex-wrap gap-x-3 gap-y-0.5 break-all">
                    <span className="w-10 shrink-0 font-semibold">{record.type}</span>
                    <span>{record.name}</span>
                    <span className="text-muted-foreground">→ {record.value ?? t("machineAddress")}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
          {unreachable && <p className="text-sm text-muted-foreground">{t("notPublishable", { ip: address.ip ?? "" })}</p>}
          {current && (
            <div role="status" className="flex flex-wrap items-center gap-2 text-sm">
              <span className="font-mono">{current.host}</span>
              <Badge variant="outline" className={cn(TONES[current.status])}>
                {t(`status.${current.status}`)}
              </Badge>
              {current.message && <span className={current.status === "error" ? "text-danger" : "text-muted-foreground"}>{serverText(current.message)}</span>}
            </div>
          )}
          {error?.text && (
            <p id={errorId} role="alert" className="text-sm text-danger">
              {error.text}
            </p>
          )}
          <div className="flex flex-wrap gap-2">
            <Button onClick={() => run("save")} disabled={!zoneId || !name.trim() || busy !== null}>
              {busy === "save" && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
              {busy === "save" ? t("saving") : t("save")}
            </Button>
            {current && (
              <Button variant="outline" className="text-danger hover:bg-destructive/15" onClick={() => run("remove")} disabled={busy !== null}>
                {busy === "remove" ? <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" /> : <Trash2 />}
                {busy === "remove" ? t("removing") : t("remove")}
              </Button>
            )}
          </div>
        </div>
      )}
    </FormSection>
  );
}
