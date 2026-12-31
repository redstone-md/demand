import {
  updateServer,
  type BridgePanel,
  type EggForm,
  type CloudPlan,
  type IdleLimits,
  type MachineChoice,
  type MemoryLimits,
  type PortLimits,
  type ServerView,
} from "@volt/api";
import { IdCard, Moon, RotateCcw, Server } from "lucide-react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { cheapest } from "@/components/clouds/money";
import { useMarketOptions } from "@/components/clouds/market";
import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { joinField, joinShown } from "@/components/servers/join-start";

export interface ServerFormProps {
  egg: EggForm;
  memory: MemoryLimits;
  ports: PortLimits;
  idle: IdleLimits;
  machines: MachineChoice[];
  /** Where automatic placement can go now; `null` while no machine is online and no cloud is connected. */
  cloud?: CloudPlan | null;
  server?: ServerView;
  bridge?: BridgePanel;
  /** A backup target is set, so a cloud machine need not keep the disk. */
  backsUp?: boolean;
}

/** The machine field's value: `auto`, `cloud`, a machine id, or empty for an older server never placed. A new server is
 * always placed automatically unless the owner picks a machine. */
export function placement({ server }: Pick<ServerFormProps, "server">): string {
  if (server?.autoCloud) return "cloud";
  if (!server || server.autoPlaced) return "auto";
  return server.machineId ?? "";
}

export const market = (server?: ServerView) => (server?.autoSpot ? "spot" : "ondemand");

type MarketChoice = ReturnType<ReturnType<typeof useMarketOptions>>[number];

type Translate = ReturnType<typeof useTranslations<"servers">>;

export function generalGroups(t: Translate, markets: MarketChoice[], props: ServerFormProps): FieldGroup[] {
  const { egg, memory, ports, idle, machines, cloud, server, bridge } = props;
  const extra = server?.extraPorts.join(", ");
  const disk = server && cloud ? cheapest(cloud.quotes, server.memoryMb, cloud.overheadMb, market(server))?.diskPerMonth : undefined;
  const choose = egg.images.length > 1;
  const groups: FieldGroup[] = [
    {
      id: "general",
      title: t("sections.general.title"),
      description: t("sections.general.text"),
      icon: IdCard,
      columns: 2,
      fields: [
        { name: "name", label: t("form.name"), defaultValue: server?.name ?? egg.name },
        ...(choose
          ? [
              {
                name: "image",
                label: t("form.image"),
                options: egg.images.map((image) => ({ value: image.reference, label: image.label })),
                defaultValue: server?.image ?? egg.images[0]?.reference,
              },
            ]
          : []),
        {
          name: "memory",
          label: t("form.memory"),
          type: "memory",
          min: memory.min,
          max: memory.max,
          hint: t(egg.properties ? "form.memoryHintMods" : "form.memoryHint", { min: memory.min, max: memory.max }),
          defaultValue: String(server?.memoryMb ?? memory.default),
        },
        // Minecraft refuses to start until its EULA is accepted; Demand writes eula.txt only with consent.
        ...(egg.eula
          ? [
              {
                name: "eula",
                label: t("form.eula"),
                type: "checkbox" as const,
                required: false,
                hint: t("form.eulaHint"),
                link: { href: "https://aka.ms/MinecraftEULA", label: t("form.eulaLink") },
                defaultValue: server?.eulaAccepted ? "on" : "",
              },
            ]
          : []),
      ],
    },
    {
      id: "placement",
      title: t("sections.placement.title"),
      description: t("sections.placement.text"),
      icon: Server,
      columns: 2,
      fields: [
        {
          name: "machine",
          label: t("form.machine"),
          required: false,
          options: [
            { value: "auto", label: t("form.auto"), hint: t("form.autoHint") },
            ...(cloud?.quotes.length || server?.autoCloud ? [{ value: "cloud", label: t("form.cloudOnly"), hint: t("form.cloudOnlyHint") }] : []),
            ...machines.map((machine) => ({
              value: machine.id,
              label: t("form.keepOn", { name: machine.online ? machine.name : t("form.offline", { name: machine.name }) }),
            })),
            ...(placement(props) ? [] : [{ value: "", label: t("form.noMachine") }]),
          ],
          defaultValue: placement(props),
        },
        {
          name: "port",
          label: t("form.port"),
          type: "number",
          min: ports.min,
          max: 65535,
          hint:
            bridge?.joinStart === "on"
              ? t("join.gamePortHint", { port: String(bridge.bridge?.port ?? "") })
              : [t("form.portHint", { min: ports.min }), ports.cloud && t("form.cloudPort", { port: String(ports.cloud) }), extra && t("form.extraPorts", { ports: extra })].filter(Boolean).join(" "),
          defaultValue: String(server?.port ?? ports.default),
        },
        ...(cloud?.quotes.length || server?.autoSpot
          ? [
              {
                name: "market",
                label: t("form.market"),
                required: false,
                hint: t(server?.autoPlaced && server.machineId ? "form.marketNext" : "form.marketHint"),
                options: markets,
                defaultValue: market(server),
              },
            ]
          : []),
      ],
    },
    {
      id: "sleep",
      title: t("sections.sleep.title"),
      description: t("sections.sleep.text"),
      icon: Moon,
      columns: 1,
      fields: [
        {
          name: "idleAfter",
          label: t("form.idleAfter"),
          type: "number",
          min: 0,
          max: idle.max,
          hint: t("form.idleAfterHint", { max: idle.max }),
          defaultValue: String(server?.idleAfter ?? idle.default),
        },
        // Only Minecraft Java players can be told to wait; `properties` marks those servers.
        ...(egg.properties ? [joinField(t, server, bridge)] : []),
        // Release needs a backup target, set on the Backups tab once the server exists.
        ...(server
          ? [
              {
                name: "idlePolicy",
                label: t("form.idlePolicy"),
                required: false,
                type: "cards" as const,
                hint: t("form.idlePolicyHint"),
                options: [
                  { value: "auto", label: t("form.idlePolicyDefault"), hint: t("form.idlePolicyDefaultHint") },
                  {
                    value: "sleep",
                    label: t("form.idlePolicySleep"),
                    hint: disk ? t("form.idlePolicySleepPrice", { price: disk }) : t("form.idlePolicySleepHint"),
                  },
                  { value: "release", label: t("form.idlePolicyRelease"), hint: t("form.idlePolicyReleaseHint") },
                ],
                defaultValue: server.idlePolicy ?? "auto",
              },
            ]
          : []),
      ],
    },
    {
      id: "crashes",
      title: t("sections.crashes.title"),
      description: t("sections.crashes.text"),
      icon: RotateCcw,
      fields: [
        {
          name: "autoRestart",
          label: t("crash.autoRestart"),
          type: "checkbox",
          required: false,
          hint: t("crash.autoRestartHint"),
          defaultValue: server?.autoRestart ? "on" : "",
        },
      ],
    },
  ];
  if (egg.countsPlayers) return groups;
  // Without a player count the clock could never stop the server, but the Stop button follows the policy too.
  return groups
    .map((group) => (group.id === "sleep" ? { ...group, fields: group.fields.filter((field) => field.name === "idlePolicy") } : group))
    .filter((group) => group.fields.length > 0);
}

/** The image travels as a hidden field when the egg offers only one. */
export const fixedImage = (egg: EggForm) => (egg.images.length > 1 ? undefined : (egg.images[0]?.reference ?? ""));

/** The groups of an existing server's form: what follows a crash belongs to its sleep. */
function settingsGroups(groups: FieldGroup[]): FieldGroup[] {
  const crashes = groups.find((group) => group.id === "crashes")?.fields ?? [];
  return groups
    .filter((group) => group.id !== "crashes")
    .map((group) =>
      group.id === "sleep" ? { ...group, columns: 2, fields: [...group.fields.map((field) => ({ ...field, wide: field.name === "idlePolicy" })), ...crashes] } : group,
    );
}

/** Name, image, memory, placement and sleep of an existing server, one of these at a time. */
export function GeneralSettingsForm(props: Required<ServerFormProps> & { only: string; onGroup: (id: string) => void }) {
  const { egg, server } = props;
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  return (
    <ActionForm
      action={updateServer}
      card
      groups={settingsGroups(generalGroups(t, markets, props))}
      only={props.only}
      onGroup={props.onGroup}
      hidden={{ id: server.id, image: fixedImage(egg), wakeShown: egg.properties ? joinShown(props.bridge) : undefined }}
      submit={t("form.save")}
      note={t("detail.settingsNote")}
    >
      {/* An automatic server starts where it last ran, so only the choice of the cloud brings a new quote. */}
      {props.cloud && props.only === "placement" && (
        <CloudQuote plan={props.cloud} memory={String(server.memoryMb)} machine={placement(props)} market={market(server)} placed={server.autoPlaced && Boolean(server.machineId)} idlePolicy={server.idlePolicy ?? ""} backsUp={props.backsUp} />
      )}
    </ActionForm>
  );
}
