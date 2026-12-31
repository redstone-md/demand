import { saveServerDomain, type DomainPanel, type ServerDomainView } from "@volt/api";
import { useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { OptionSelect } from "@/components/app/option-select";
import { ByCountry } from "@/components/domains/by-country";
import { previewRecords } from "@/components/domains/records";
import { BY_COUNTRY, wayLabel } from "@/components/domains/ways";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface ServerDomainDialogProps {
  serverId: string;
  panel: DomainPanel;
  /** The name to change; `null` for a new one. */
  current: ServerDomainView | null;
  onClose: () => void;
}

/** A name in one of the owner's zones, the address it leads to, and the records that makes. */
export function ServerDomainDialog({ serverId, panel, current, onClose }: ServerDomainDialogProps) {
  const t = useTranslations("domains.field");
  const actionMessage = useActionMessage();
  const router = useRouter();
  const id = useId();
  const [zoneId, setZoneId] = useState(current?.zoneId ?? panel.zones[0]?.id ?? "");
  const [name, setName] = useState(current?.name ?? "");
  const [leadsTo, setLeadsTo] = useState(current?.leadsTo ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const [badName, setBadName] = useState(false);
  const zone = panel.zones.find((choice) => choice.id === zoneId);
  const way = panel.ways.find((choice) => (choice.id ?? "") === leadsTo) ?? panel.ways[0];
  const address = { ip: way.ip ?? null, publishable: way.publishable };
  const byCountry = way.id === BY_COUNTRY;
  const records = zone && name.trim() && !byCountry ? previewRecords(name, zone.name, address, way.port, panel.services) : [];

  const save = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError(undefined);
    try {
      await saveServerDomain({ id: serverId, zoneId, name, domain: current?.id ?? "new", leadsTo });
      router.refresh();
      onClose();
    } catch (failure) {
      setBadName(Boolean((failure as { fieldErrors?: Record<string, string[]> }).fieldErrors?.name));
      setError(actionMessage(failure, "name"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog open onOpenChange={(next) => !next && !busy && onClose()}>
      <DialogContent>
        <form onSubmit={save} className="grid min-w-0 gap-4">
          <DialogHeader>
            <DialogTitle>{t(current ? "changeTitle" : "newTitle")}</DialogTitle>
            <DialogDescription>{t("lead")}</DialogDescription>
          </DialogHeader>
          <div className="grid grid-cols-2 items-start gap-3">
            <div className="grid min-w-0 gap-2">
              <Label htmlFor={`${id}-name`}>{t("name")}</Label>
              <Input
                id={`${id}-name`}
                value={name}
                autoComplete="off"
                autoCapitalize="none"
                spellCheck={false}
                autoFocus
                required
                aria-describedby={`${id}-hint`}
                aria-invalid={(error && badName) || undefined}
                onChange={(event) => setName(event.target.value)}
              />
            </div>
            <div className="grid min-w-0 gap-2">
              <Label htmlFor={`${id}-zone`}>{t("zone")}</Label>
              <OptionSelect id={`${id}-zone`} value={zoneId} onValueChange={setZoneId} options={panel.zones.map((choice) => ({ value: choice.id, label: choice.name }))} />
            </div>
            <p id={`${id}-hint`} role={error ? "alert" : undefined} className={error ? "col-span-2 text-sm text-danger" : "col-span-2 text-xs text-muted-foreground"}>
              {error ?? t("nameHint")}
            </p>
          </div>
          {panel.ways.length > 1 && (
            <div className="grid gap-2">
              <Label htmlFor={`${id}-leads`}>{t("leadsTo")}</Label>
              <OptionSelect
                id={`${id}-leads`}
                value={leadsTo}
                onValueChange={setLeadsTo}
                options={panel.ways.map((choice) => ({ value: choice.id ?? "", label: [wayLabel(choice, t), choice.id === BY_COUNTRY ? undefined : choice.ip].filter(Boolean).join(" · ") }))}
              />
            </div>
          )}
          {byCountry && <ByCountry panel={panel} />}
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
          {!byCountry && address.ip !== null && !address.publishable && <p className="text-sm text-muted-foreground">{t("notPublishable", { ip: address.ip })}</p>}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={busy} onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button type="submit" disabled={busy || !zoneId || !name.trim()}>
              {busy && <CubeSpinner />} {t("save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
