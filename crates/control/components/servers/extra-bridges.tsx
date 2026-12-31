import { removeExtraBridge, saveExtraBridge, type BridgePanel, type ExtraBridgeView, type ServerView } from "@volt/api";
import { MoreVertical, Pencil, Plus, Split, Trash2 } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CountryPicker } from "@/components/app/country-picker";
import { CopyButton } from "@/components/app/copy-button";
import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { joined } from "@/components/servers/address";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useCountryName } from "@/lib/i18n/use-country-name";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface ExtraBridgesProps {
  server: ServerView;
  panel: BridgePanel;
}

/** Further bridges of the server, for players who cannot reach the first; shown once there is a first one. */
export function ExtraBridges({ server, panel }: ExtraBridgesProps) {
  const t = useTranslations("servers.bridge.extra");
  const actionMessage = useActionMessage();
  const country = useCountryName();
  const router = useRouter();
  /** The bridge in the dialog; `null` for a new one. */
  const [edited, setEdited] = useState<ExtraBridgeView | null>();
  const [removing, setRemoving] = useState<string>();
  const [error, setError] = useState<string>();
  const { extras } = panel;

  const remove = async (bridge: string) => {
    setRemoving(bridge);
    setError(undefined);
    try {
      await removeExtraBridge({ id: server.id, bridge });
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setRemoving(undefined);
    }
  };

  return (
    <FormSection stacked title={t("title")} description={t("text")} icon={Split}>
      <div className="grid gap-3">
        {extras.length > 0 && (
          <ul className="grid gap-2">
            {extras.map((bridge) => {
              const address = joined({ host: bridge.host, port: bridge.port, bridged: true });
              return (
                <li key={bridge.id} className="flex items-center gap-2 rounded-xl border bg-muted/40 py-3 pr-2 pl-4">
                  <div className="min-w-0 flex-1">
                    <p title={bridge.machine} className="truncate text-sm font-medium">{bridge.machine}</p>
                    <p className="font-mono text-xs break-all text-muted-foreground">{address ?? t("unknown")}</p>
                    {bridge.countries.length > 0 && <p className="mt-0.5 text-xs break-words text-muted-foreground">{t("countriesHere", { list: bridge.countries.map(country).join(", ") })}</p>}
                  </div>
                  {!bridge.online && (
                    <Badge variant="outline" className="shrink-0 text-muted-foreground">
                      {t("offline")}
                    </Badge>
                  )}
                  {address && <CopyButton text={address} label={t("copy", { machine: bridge.machine })} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />}
                  <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                      <Button variant="ghost" size="icon" disabled={removing === bridge.id} aria-label={t("actions", { machine: bridge.machine })}>
                        {removing === bridge.id ? <CubeSpinner /> : <MoreVertical />}
                      </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                      <DropdownMenuItem onSelect={() => setEdited(bridge)}>
                        <Pencil />
                        {t("change")}
                      </DropdownMenuItem>
                      <DropdownMenuItem variant="destructive" onSelect={() => remove(bridge.id)}>
                        <Trash2 />
                        {t("remove")}
                      </DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </li>
              );
            })}
          </ul>
        )}
        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
        {extras.length < panel.maxExtras && (
          <Button variant="outline" className="justify-self-start" onClick={() => setEdited(null)}>
            <Plus />
            {t("add")}
          </Button>
        )}
        {edited !== undefined && <ExtraBridgeDialog server={server} panel={panel} current={edited} onClose={() => setEdited(undefined)} />}
      </div>
    </FormSection>
  );
}

function ExtraBridgeDialog({ server, panel, current, onClose }: ExtraBridgesProps & { current: ExtraBridgeView | null; onClose: () => void }) {
  const t = useTranslations("servers.bridge.extra");
  const bridge = useTranslations("servers.bridge");
  // Kept from the opening: the saved machine leaves a fresh list, and the form would go before it can close the dialog.
  const [free] = useState(() => {
    const used = new Set([panel.bridge?.machineId, ...panel.extras.map((extra) => extra.machineId)]);
    return panel.machines.filter((machine) => machine.id === current?.machineId || !used.has(machine.id));
  });
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t(current ? "changeTitle" : "newTitle")}</DialogTitle>
          <DialogDescription>{free.length ? t("dialogText", { port: panel.tunnelPort }) : t("noMachine")}</DialogDescription>
        </DialogHeader>
        {free.length > 0 && (
          <ActionForm
            action={saveExtraBridge}
            onDone={onClose}
            hidden={{ id: server.id, bridge: current?.id ?? "", links: String(current?.links ?? "") }}
            submit={bridge("save")}
            fields={[
              {
                name: "machine",
                label: bridge("machine"),
                options: free.map(({ id, name, owner, online }) => {
                  const named = owner ? `${name} · ${owner}` : name;
                  return { value: id, label: online ? named : bridge("offline", { name: named }) };
                }),
                defaultValue: current?.machineId,
              },
              { name: "port", label: bridge("port"), type: "number", min: 1024, max: 65535, hint: t("portHint"), defaultValue: String(current?.port ?? panel.bridge?.port ?? server.port) },
              { name: "publicHost", label: bridge("publicHost"), required: false, hint: bridge("publicHostHint"), defaultValue: current?.publicHost ?? "" },
            ]}
          >
            <CountryPicker name="countries" label={t("countries")} hint={t("countriesHint")} defaultValue={current?.countries} />
          </ActionForm>
        )}
      </DialogContent>
    </Dialog>
  );
}
