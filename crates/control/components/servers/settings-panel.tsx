import type { ServerDetailPage } from "@volt/api";
import { DoorOpen, IdCard, Moon, Network, Package, Palmtree, Server, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { SettingCard, SettingGrid } from "@/components/app/setting-card";
import { Pane, SettingsPanes, type PaneMark } from "@/components/app/settings-panes";
import { ServerDomainField } from "@/components/domains/server-domain-field";
import { PackLink } from "@/components/packs/pack-invite";
import { ServerPack } from "@/components/packs/server-pack";
import { BridgesCard } from "@/components/servers/bridges/bridges-card";
import { DeleteServerForm } from "@/components/servers/delete-server-form";
import { JoinCloud, joinCloudShown } from "@/components/servers/join-cloud";
import { SafetySettings } from "@/components/servers/safety-settings";
import { GeneralSettingsForm } from "@/components/servers/server-form";
import { ServerPorts } from "@/components/servers/server-ports";
import { WaitingRoom } from "@/components/servers/waiting-room";
import { WakeList } from "@/components/servers/wake-list";

/** Sections that share one form, so a change in one is not lost by saving another. */
const SHARED = ["general", "placement", "sleep"];

/** The settings of a server: a few sections of cards, each card saved on its own. */
export function ServerSettingsPanel({ data }: { data: ServerDetailPage }) {
  const t = useTranslations("servers");
  const tPacks = useTranslations("packs.invite");
  const { server, egg, bridge } = data;
  const removable = server.capabilities.includes("server.create_delete");
  const joinCloud = joinCloudShown(data);
  const withPack = Boolean(data.pack || data.takesPacks);
  const entry = Boolean(bridge.wakeList || joinCloud);
  const panes: PaneMark[] = [
    { id: "general", label: t("sections.general.title"), icon: IdCard, also: ["resources", "pack"] },
    { id: "placement", label: t("sections.placement.title"), icon: Server, also: ["safety"] },
    ...(egg ? [{ id: "sleep", label: t("sections.sleep.title"), icon: Moon, also: ["crashes"] }] : []),
    { id: "address", label: t("sections.address"), icon: Network, also: ["bridge", "domain", "ports"] },
    ...(entry ? [{ id: "entry", label: t("sections.entry"), icon: DoorOpen, also: ["wakers", "cloud"] }] : []),
    ...(bridge.waitingRoom ? [{ id: "waiting", label: t("waiting.title"), icon: Palmtree }] : []),
    ...(removable ? [{ id: "danger", label: t("sections.danger.title"), icon: TriangleAlert, danger: true }] : []),
  ];
  return (
    <SettingsPanes bare label={t("tabs.settings")} name={`settings:${server.id}`} panes={panes}>
      {(open, onOpen) => (
        <>
          <Pane bare open={SHARED.includes(open)}>
            <div className="grid gap-3.5">
              {egg ? (
                <GeneralSettingsForm
                  egg={egg}
                  memory={data.memory}
                  ports={data.ports}
                  idle={data.idle}
                  machines={data.machines}
                  cloud={data.cloud ?? null}
                  server={server}
                  bridge={bridge}
                  backsUp={data.onDemand.hasBackupTarget}
                  only={SHARED.includes(open) ? open : SHARED[0]}
                  onGroup={onOpen}
                />
              ) : (
                <SettingCard title={t("sections.general.title")} icon={IdCard}>
                  <TileEmpty>{t("detail.eggGone")}</TileEmpty>
                </SettingCard>
              )}
              {withPack && (
                <SettingCard hidden={open !== "general"} title={t("sections.pack.title")} description={data.pack ? t("sections.pack.text") : tPacks("text")} icon={Package} action={!data.pack && <PackLink serverId={server.id} />}>
                  {data.pack && <ServerPack serverId={server.id} pack={data.pack} />}
                </SettingCard>
              )}
              <div hidden={open !== "placement"}>
                <SafetySettings server={server} panel={data.safety} />
              </div>
            </div>
          </Pane>
          <Pane bare open={open === "address"}>
            <div className="grid gap-3.5">
              <BridgesCard server={server} panel={bridge} ports={data.ports} />
              <SettingGrid>
                {data.domain && <ServerDomainField serverId={server.id} panel={data.domain} />}
                <ServerPorts server={server} />
              </SettingGrid>
            </div>
          </Pane>
          {entry && (
            <Pane bare open={open === "entry"}>
              <SettingGrid>
                {bridge.wakeList && <WakeList server={server} panel={bridge.wakeList} />}
                {joinCloud && <JoinCloud data={data} />}
              </SettingGrid>
            </Pane>
          )}
          {bridge.waitingRoom && (
            <Pane bare open={open === "waiting"}>
              <WaitingRoom server={server} panel={bridge.waitingRoom} />
            </Pane>
          )}
          {removable && (
            <Pane bare open={open === "danger"}>
              <SettingCard danger title={t("sections.danger.title")} description={t("sections.danger.text")} icon={TriangleAlert}>
                <DeleteServerForm id={server.id} name={server.name} />
              </SettingCard>
            </Pane>
          )}
        </>
      )}
    </SettingsPanes>
  );
}
