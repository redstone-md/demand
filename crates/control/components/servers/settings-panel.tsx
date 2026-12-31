import type { ServerDetailPage } from "@volt/api";
import {
  CloudCog,
  CopyCheck,
  EthernetPort,
  Globe,
  IdCard,
  MemoryStick,
  Moon,
  Network,
  Package,
  Palmtree,
  RotateCcw,
  Server,
  TriangleAlert,
  UserRoundCheck,
} from "lucide-react";
import { useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { Pane, SettingsPanes, type PaneMark } from "@/components/app/settings-panes";
import { useMarketOptions } from "@/components/clouds/market";
import { ServerDomainField } from "@/components/domains/server-domain-field";
import { FormSection } from "@/components/forms/form-section";
import { PackInvite } from "@/components/packs/pack-invite";
import { ServerPack } from "@/components/packs/server-pack";
import { BridgeSettingsForm } from "@/components/servers/bridge-form";
import { ExtraBridges } from "@/components/servers/extra-bridges";
import { EntranceSection } from "@/components/servers/entrance-section";
import { JoinCloud, joinCloudShown } from "@/components/servers/join-cloud";
import { DeleteServerForm } from "@/components/servers/delete-server-form";
import { ServerPorts } from "@/components/servers/server-ports";
import { WaitingRoom } from "@/components/servers/waiting-room";
import { WakeList } from "@/components/servers/wake-list";
import { SafetySettings } from "@/components/servers/safety-settings";
import { GeneralSettingsForm, generalGroups } from "@/components/servers/server-form";

/** Icons of the sections the general form has; one it adds later gets the server's. */
const ICONS = { general: IdCard, resources: MemoryStick, placement: Server, sleep: Moon, crashes: RotateCcw } as const;

/** The settings of a server by section: its own form split over the first ones, then its domain, bridge and deletion. */
export function ServerSettingsPanel({ data }: { data: ServerDetailPage }) {
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  const { server, egg } = data;
  const form = egg && { egg, memory: data.memory, ports: data.ports, idle: data.idle, machines: data.machines, cloud: data.cloud ?? null, server, bridge: data.bridge, backsUp: data.onDemand.hasBackupTarget };
  const groups = form ? generalGroups(t, markets, form).map((group) => group.id) : ["general"];
  const removable = server.capabilities.includes("server.create_delete");
  const joinCloud = joinCloudShown(data);
  const panes: PaneMark[] = [
    ...groups.map((id) => ({
      id,
      label: t(`sections.${id}.title` as "sections.general.title"),
      icon: ICONS[id as keyof typeof ICONS] ?? Server,
    })),
    ...(data.pack || data.takesPacks ? [{ id: "pack", label: t("sections.pack.title"), icon: Package }] : []),
    ...(data.domain ? [{ id: "domain", label: t("sections.domain"), icon: Globe }] : []),
    { id: "bridge", label: t("sections.bridge"), icon: Network },
    { id: "ports", label: t("ports.title"), icon: EthernetPort },
    ...(data.bridge.wakeList ? [{ id: "wakers", label: t("wakeList.title"), icon: UserRoundCheck }] : []),
    ...(joinCloud ? [{ id: "cloud", label: t("joinCloud.title"), icon: CloudCog }] : []),
    ...(data.bridge.waitingRoom ? [{ id: "waiting", label: t("waiting.title"), icon: Palmtree }] : []),
    { id: "safety", label: t("safety.title"), icon: CopyCheck },
    ...(removable ? [{ id: "danger", label: t("sections.danger.title"), icon: TriangleAlert, danger: true }] : []),
  ];
  const bridge = <BridgeSettingsForm server={server} panel={data.bridge} ports={data.ports} />;
  return (
    <SettingsPanes label={t("tabs.settings")} name={`settings:${server.id}`} panes={panes}>
      {(open, onOpen) => (
        <>
          <div hidden={!groups.includes(open)} className="flex min-h-0 flex-1 flex-col [&[hidden]]:hidden">
            {form ? (
              <GeneralSettingsForm {...form} only={groups.includes(open) ? open : groups[0]} onGroup={onOpen} />
            ) : (
              <Pane open>
                <TileEmpty>{t("detail.eggGone")}</TileEmpty>
              </Pane>
            )}
          </div>
          {(data.pack || data.takesPacks) && (
            <Pane open={open === "pack"}>
              <FormSection title={t("sections.pack.title")} description={t("sections.pack.text")} icon={Package} stacked>
                {data.pack ? <ServerPack serverId={server.id} pack={data.pack} /> : <PackInvite serverId={server.id} />}
              </FormSection>
            </Pane>
          )}
          {data.domain && (
            <Pane open={open === "domain"}>
              <ServerDomainField serverId={server.id} panel={data.domain} />
            </Pane>
          )}
          <Pane open={open === "bridge"}>
            {data.bridge.entrance && <EntranceSection server={server} offer={data.bridge.entrance} />}
            {!data.bridge.entrance && bridge}
            {data.bridge.entrance && !data.bridge.entrance.used && (
              <details open={Boolean(data.bridge.bridge)} className="mt-6 border-t pt-4">
                <summary className="cursor-pointer py-2 text-sm font-medium">{t("entrance.byHand")}</summary>
                <div className="pt-4">{bridge}</div>
              </details>
            )}
            {/* The bar of the form above reaches out over the pane's padding, so this keeps clear of it. */}
            {data.bridge.bridge && (
              <div className="mt-6 border-t pt-6 @xl:mt-7">
                <ExtraBridges server={server} panel={data.bridge} />
              </div>
            )}
          </Pane>
          <Pane open={open === "ports"}>
            <ServerPorts server={server} />
          </Pane>
          {data.bridge.wakeList && (
            <Pane open={open === "wakers"}>
              <WakeList server={server} panel={data.bridge.wakeList} />
            </Pane>
          )}
          {joinCloud && (
            <Pane open={open === "cloud"}>
              <JoinCloud data={data} />
            </Pane>
          )}
          {data.bridge.waitingRoom && (
            <Pane open={open === "waiting"}>
              <WaitingRoom server={server} panel={data.bridge.waitingRoom} />
            </Pane>
          )}
          <div hidden={open !== "safety"} className="flex min-h-0 flex-1 flex-col [&[hidden]]:hidden">
            <SafetySettings server={server} panel={data.safety} />
          </div>
          {removable && (
            <Pane open={open === "danger"}>
              <FormSection title={t("sections.danger.title")} description={t("sections.danger.text")} icon={TriangleAlert} stacked>
                <DeleteServerForm id={server.id} name={server.name} />
              </FormSection>
            </Pane>
          )}
        </>
      )}
    </SettingsPanes>
  );
}
