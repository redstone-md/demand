import type { ServerDetailPage } from "@volt/api";
import { Globe, IdCard, MemoryStick, Moon, Network, Package, RotateCcw, Server, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { Pane, SettingsPanes, type PaneMark } from "@/components/app/settings-panes";
import { useMarketOptions } from "@/components/clouds/market";
import { ServerDomainField } from "@/components/domains/server-domain-field";
import { FormSection } from "@/components/forms/form-section";
import { ServerPack } from "@/components/packs/server-pack";
import { BridgeSettingsForm } from "@/components/servers/bridge-form";
import { EntranceSection } from "@/components/servers/entrance-section";
import { DeleteServerForm } from "@/components/servers/delete-server-form";
import { GeneralSettingsForm, generalGroups } from "@/components/servers/server-form";

/** Icons of the sections the general form has; one it adds later gets the server's. */
const ICONS = { general: IdCard, resources: MemoryStick, placement: Server, sleep: Moon, crashes: RotateCcw } as const;

/** The settings of a server by section: its own form split over the first ones, then its domain, bridge and deletion. */
export function ServerSettingsPanel({ data }: { data: ServerDetailPage }) {
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  const { server, egg } = data;
  const form = egg && { egg, memory: data.memory, ports: data.ports, idle: data.idle, machines: data.machines, cloud: data.cloud ?? null, server, bridge: data.bridge };
  const groups = form ? generalGroups(t, markets, form).map((group) => group.id) : ["general"];
  const removable = server.capabilities.includes("server.create_delete");
  const panes: PaneMark[] = [
    ...groups.map((id) => ({
      id,
      label: t(`sections.${id}.title` as "sections.general.title"),
      icon: ICONS[id as keyof typeof ICONS] ?? Server,
    })),
    ...(data.pack ? [{ id: "pack", label: t("sections.pack.title"), icon: Package }] : []),
    ...(data.domain ? [{ id: "domain", label: t("sections.domain"), icon: Globe }] : []),
    { id: "bridge", label: t("sections.bridge"), icon: Network },
    ...(removable ? [{ id: "danger", label: t("sections.danger.title"), icon: TriangleAlert, danger: true }] : []),
  ];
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
          {data.pack && (
            <Pane open={open === "pack"}>
              <FormSection title={t("sections.pack.title")} description={t("sections.pack.text")} icon={Package} stacked>
                <ServerPack serverId={server.id} pack={data.pack} />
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
            {!data.bridge.entrance?.used && (
              <div className={data.bridge.entrance ? "mt-6 border-t pt-6" : undefined}>
                <BridgeSettingsForm server={server} panel={data.bridge} machines={data.machines} ports={data.ports} />
              </div>
            )}
          </Pane>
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
