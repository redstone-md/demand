import {
  updateServer,
  updateServerVariables,
  type BridgePanel,
  type EggForm,
  type CloudPlan,
  type IdleLimits,
  type MachineChoice,
  type MemoryLimits,
  type PortLimits,
  type ServerView,
} from "@volt/api";
import { Gamepad2, IdCard, MemoryStick, Moon, RotateCcw, Server } from "lucide-react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { useMarketOptions } from "@/components/clouds/market";
import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import type { Field } from "@/components/forms/use-action-form";
import { joinField, joinShown } from "@/components/servers/join-start";
import { LockedVariables } from "@/components/servers/locked-variables";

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
}

/** The machine field's value: `auto`, a machine id, or empty for an older server never placed. A new server is
 * always placed automatically unless the owner picks a machine. */
export function placement({ server }: Pick<ServerFormProps, "server">): string {
  if (!server || server.autoPlaced) return "auto";
  return server.machineId ?? "";
}

export const market = (server?: ServerView) => (server?.autoSpot ? "spot" : "ondemand");

type MarketChoice = ReturnType<ReturnType<typeof useMarketOptions>>[number];

type Translate = ReturnType<typeof useTranslations<"servers">>;

export function generalGroups(t: Translate, markets: MarketChoice[], props: ServerFormProps): FieldGroup[] {
  const { egg, memory, ports, idle, machines, cloud, server, bridge } = props;
  const extra = server?.extraPorts.join(", ");
  const choose = egg.images.length > 1;
  const groups: FieldGroup[] = [
    {
      id: "general",
      title: t("sections.general.title"),
      description: t("sections.general.text"),
      icon: IdCard,
      columns: choose ? 2 : 1,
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
      id: "resources",
      title: t("sections.resources.title"),
      description: t("sections.resources.text"),
      icon: MemoryStick,
      columns: 2,
      fields: [
        {
          name: "memory",
          label: t("form.memory"),
          type: "memory",
          min: memory.min,
          max: memory.max,
          hint: t("form.memoryHint", { min: memory.min, max: memory.max }),
          defaultValue: String(server?.memoryMb ?? memory.default),
        },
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
              : [t("form.portHint", { min: ports.min }), extra && t("form.extraPorts", { ports: extra })].filter(Boolean).join(" "),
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
      columns: 2,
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
                hint: t("form.idlePolicyHint"),
                options: [
                  { value: "", label: t("form.idlePolicyDefault") },
                  { value: "sleep", label: t("form.idlePolicySleep") },
                  { value: "release", label: t("form.idlePolicyRelease") },
                ],
                defaultValue: server.idlePolicy ?? "",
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
  // Without a player count the setting could never stop the server.
  return egg.countsPlayers ? groups : groups.filter((group) => group.id !== "sleep");
}

/** The variables of the game its owner may change. */
export function gameFields(egg: EggForm): Field[] {
  return egg.variables
    .filter((variable) => variable.editable)
    .map((variable) => ({
      name: variable.field,
      label: variable.name,
      hint: variable.description || undefined,
      defaultValue: variable.value,
      required: variable.required,
    }));
}

function gameGroup(t: Translate, egg: EggForm): FieldGroup[] {
  const fields = gameFields(egg);
  if (fields.length === 0) return [];
  return [
    {
      id: "game",
      title: t("sections.game.title"),
      description: t("sections.game.text"),
      icon: Gamepad2,
      columns: 3,
      fields,
    },
  ];
}

/** The image travels as a hidden field when the egg offers only one. */
export const fixedImage = (egg: EggForm) => (egg.images.length > 1 ? undefined : (egg.images[0]?.reference ?? ""));

/** Name, image, memory and placement of an existing server. */
export function GeneralSettingsForm(props: Required<ServerFormProps> & { only: string; onGroup: (id: string) => void }) {
  const { egg, server } = props;
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  return (
    <ActionForm
      action={updateServer}
      groups={generalGroups(t, markets, props)}
      only={props.only}
      onGroup={props.onGroup}
      hidden={{ id: server.id, image: fixedImage(egg), wakeShown: egg.properties ? joinShown(props.bridge) : undefined }}
      submit={t("form.save")}
      note={t("detail.settingsNote")}
    >
      {/* An automatic server starts where it last ran, so a new quote would not apply. */}
      {props.cloud && props.only === "placement" && !(server.autoPlaced && server.machineId) && (
        <CloudQuote plan={props.cloud} memory={String(server.memoryMb)} machine={placement(props)} market={market(server)} />
      )}
    </ActionForm>
  );
}

/** The egg variables of an existing server: editable ones as fields, the rest read-only. */
export function GameSettingsForm({ egg, server }: { egg: EggForm; server: ServerView }) {
  const t = useTranslations("servers");
  return (
    <ActionForm action={updateServerVariables} groups={gameGroup(t, egg)} only="game" hidden={{ id: server.id }} submit={t("form.save")}>
      <LockedVariables variables={egg.variables.filter((variable) => !variable.editable)} />
    </ActionForm>
  );
}
