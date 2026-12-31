import { removeExtraBridge, setServerEntrance, updateServerBridge, type BridgePanel, type ExtraBridgeView, type PortLimits, type PublicAddress, type ServerView } from "@volt/api";
import { DoorOpen, Pencil, Plus, Power, Trash2, Waypoints } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { SettingCard } from "@/components/app/setting-card";
import { RowMenu, SettingRow, SettingRows } from "@/components/app/setting-row";
import { useRowAction } from "@/components/app/use-row-action";
import { ActionForm } from "@/components/forms/action-form";
import { joined } from "@/components/servers/address";
import { ExtraBridgeDialog, MainBridgeDialog } from "@/components/servers/bridges/bridge-dialogs";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenuItem } from "@/components/ui/dropdown-menu";
import { useCountryName } from "@/lib/i18n/use-country-name";

interface BridgesCardProps {
  server: ServerView;
  panel: BridgePanel;
  ports: PortLimits;
}

/** The row that is busy or edited, when it is the first bridge. */
const MAIN = "main";

/** Where players connect: the first bridge and further ones in one list, or the game's machine while there are none. */
export function BridgesCard({ server, panel, ports }: BridgesCardProps) {
  const t = useTranslations("servers.bridge");
  const country = useCountryName();
  const { busy, run, alert } = useRowAction();
  /** What the dialog changes: the first bridge, a further one, or `null` for one more. */
  const [edited, setEdited] = useState<typeof MAIN | ExtraBridgeView | null>();
  const { bridge, extras, entrance, address } = panel;
  const main = bridge && panel.machines.find((machine) => machine.id === bridge.machineId);
  // Those who cannot change the bridge are not told the machines.
  const name = main?.name ?? (entrance?.used ? entrance.machine : "");
  const offered = entrance && !entrance.used ? entrance : null;
  const add = (!bridge || extras.length < panel.maxExtras) && (
    <Button size="sm" variant="outline" onClick={() => setEdited(bridge ? null : MAIN)}>
      <Plus /> {t(bridge || !offered ? "add" : "byHand")}
    </Button>
  );
  const close = () => setEdited(undefined);
  return (
    <SettingCard title={t("title")} description={t("text")} icon={Waypoints} action={add}>
      {offered && !bridge && <Offer server={server} machine={offered.machine} address={offered.address} />}
      <SettingRows>
        {address && (
          <SettingRow
            title={<Address address={address} unknown={t("unknown")} />}
            badge={
              bridge ? (
                <>
                  {extras.length > 0 && <Badge variant="secondary">{t("main")}</Badge>}
                  {main && !main.online && <Offline />}
                </>
              ) : undefined
            }
            detail={!bridge ? t("direct") : name ? t("through", { machine: name }) : t("viaBridge")}
          >
            <CopyAddress address={address} />
            {bridge && (
              <RowMenu label={t("actions", { machine: name })} busy={busy.includes(MAIN)}>
                {entrance?.used ? (
                  <DropdownMenuItem variant="destructive" onSelect={() => run(MAIN, () => setServerEntrance({ id: server.id, on: "" }))}>
                    <Power /> {t("leave")}
                  </DropdownMenuItem>
                ) : (
                  <>
                    <DropdownMenuItem onSelect={() => setEdited(MAIN)}>
                      <Pencil /> {t("change")}
                    </DropdownMenuItem>
                    {offered && (
                      <DropdownMenuItem onSelect={() => run(MAIN, () => setServerEntrance({ id: server.id, on: "on" }))}>
                        <DoorOpen /> {t("switch", { address: joined(offered.address) ?? offered.machine })}
                      </DropdownMenuItem>
                    )}
                    <DropdownMenuItem variant="destructive" onSelect={() => run(MAIN, () => updateServerBridge({ id: server.id }))}>
                      <Trash2 /> {t("remove")}
                    </DropdownMenuItem>
                  </>
                )}
              </RowMenu>
            )}
          </SettingRow>
        )}
        {extras.map((extra) => {
          const own = { host: extra.host, port: extra.port, bridged: true };
          return (
            <SettingRow
              key={extra.id}
              title={<Address address={own} unknown={t("unknown")} />}
              badge={!extra.online && <Offline />}
              detail={[t("through", { machine: extra.machine }), extra.countries.length > 0 && t("countriesHere", { list: extra.countries.map(country).join(", ") })].filter(Boolean).join(" · ")}
            >
              <CopyAddress address={own} />
              <RowMenu label={t("actions", { machine: extra.machine })} busy={busy.includes(extra.id)}>
                <DropdownMenuItem onSelect={() => setEdited(extra)}>
                  <Pencil /> {t("change")}
                </DropdownMenuItem>
                <DropdownMenuItem variant="destructive" onSelect={() => run(extra.id, () => removeExtraBridge({ id: server.id, bridge: extra.id }))}>
                  <Trash2 /> {t("remove")}
                </DropdownMenuItem>
              </RowMenu>
            </SettingRow>
          );
        })}
      </SettingRows>
      {alert}
      {edited === MAIN && <MainBridgeDialog server={server} panel={panel} ports={ports} onClose={close} />}
      {edited !== undefined && edited !== MAIN && <ExtraBridgeDialog server={server} panel={panel} current={edited} onClose={close} />}
    </SettingCard>
  );
}

/** The lasting address the server could have at the entrance, one press away. */
function Offer({ server, machine, address }: { server: ServerView; machine: string; address: PublicAddress }) {
  const t = useTranslations("servers.entrance");
  return (
    <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-primary/40 bg-primary/10 p-4">
      <div className="min-w-0 flex-1 basis-60 space-y-1">
        <p className="font-mono text-sm font-semibold break-all">{joined(address) ?? t("unknown", { machine })}</p>
        <p className="text-sm text-muted-foreground">{t("offerText", { machine })}</p>
      </div>
      <ActionForm action={setServerEntrance} hidden={{ id: server.id, on: "on" }} submit={t("use")} />
    </div>
  );
}

function Address({ address, unknown }: { address: PublicAddress; unknown: string }) {
  const shown = joined(address);
  return shown ? <span className="font-mono break-all">{shown}</span> : <span className="text-muted-foreground">{unknown}</span>;
}

function CopyAddress({ address }: { address: PublicAddress }) {
  const t = useTranslations("servers.bridge");
  const shown = joined(address);
  if (!shown) return null;
  return <CopyButton text={shown} label={t("copy", { address: shown })} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />;
}

function Offline() {
  const t = useTranslations("servers.bridge");
  return (
    <Badge variant="outline" className="text-muted-foreground">
      {t("offlineBadge")}
    </Badge>
  );
}
