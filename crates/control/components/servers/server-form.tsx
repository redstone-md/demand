import {
  createServer,
  updateServer,
  updateServerVariables,
  type EggForm,
  type CloudPlan,
  type IdleLimits,
  type MachineChoice,
  type MemoryLimits,
  type PortLimits,
  type ServerView,
} from "@volt/api";
import { Gamepad2, IdCard, MemoryStick, Moon, Server } from "lucide-react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { useMarketOptions } from "@/components/clouds/market";
import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { LockedVariables } from "@/components/servers/locked-variables";

interface FormProps {
  egg: EggForm;
  memory: MemoryLimits;
  ports: PortLimits;
  idle: IdleLimits;
  machines: MachineChoice[];
  /** Automatic placement in the owner's clouds; `null` without cloud accounts. */
  cloud?: CloudPlan | null;
  server?: ServerView;
}

/** The machine field's value: a machine id, `auto` for the cheapest cloud, or empty. A new server goes to
 * the only machine there is, the common self-hosted case, or to the cloud when there is no machine. */
function placement({ machines, cloud, server }: FormProps): string {
  if (server) return server.autoPlaced ? "auto" : (server.machineId ?? "");
  if (machines.length === 1) return machines[0].id;
  return machines.length === 0 && cloud ? "auto" : "";
}

const market = (server?: ServerView) => (server?.autoSpot ? "spot" : "ondemand");

type MarketChoice = ReturnType<ReturnType<typeof useMarketOptions>>[number];

type Translate = ReturnType<typeof useTranslations<"servers">>;

function generalGroups(t: Translate, markets: MarketChoice[], props: FormProps): FieldGroup[] {
  const { egg, memory, ports, idle, machines, cloud, server } = props;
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
          type: "number",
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
            { value: "", label: t("form.noMachine") },
            ...(cloud || server?.autoPlaced ? [{ value: "auto", label: t("form.autoCloud") }] : []),
            ...machines.map((machine) => ({
              value: machine.id,
              label: machine.online ? machine.name : t("form.offline", { name: machine.name }),
            })),
          ],
          defaultValue: placement(props),
        },
        {
          name: "port",
          label: t("form.port"),
          type: "number",
          min: ports.min,
          max: 65535,
          hint: t("form.portHint", { min: ports.min }),
          defaultValue: String(server?.port ?? ports.default),
        },
        ...(cloud?.quotes.length || server?.autoPlaced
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
  ];
  // Only Minecraft Java reports players today; elsewhere the setting could never stop the server.
  return egg.properties ? groups : groups.filter((group) => group.id !== "sleep");
}

function gameGroup(t: Translate, egg: EggForm): FieldGroup[] {
  const editable = egg.variables.filter((variable) => variable.editable);
  if (editable.length === 0) return [];
  return [
    {
      id: "game",
      title: t("sections.game.title"),
      description: t("sections.game.text"),
      icon: Gamepad2,
      columns: 2,
      fields: editable.map((variable) => ({
        name: variable.field,
        label: variable.name,
        hint: variable.description || undefined,
        defaultValue: variable.value,
        required: variable.required,
      })),
    },
  ];
}

/** The image travels as a hidden field when the egg offers only one. */
const fixedImage = (egg: EggForm) => (egg.images.length > 1 ? undefined : (egg.images[0]?.reference ?? ""));

/** Every setting of a new server, by category, in one form. `owner` is the account it goes to. */
export function NewServerForm(props: Omit<FormProps, "server"> & { owner: string }) {
  const { egg } = props;
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  return (
    <ActionForm
      action={createServer}
      groups={[...generalGroups(t, markets, props), ...gameGroup(t, egg)]}
      hidden={{ egg: egg.id, image: fixedImage(egg), owner: props.owner }}
      submit={t("form.create")}
    >
      {props.cloud && <CloudQuote plan={props.cloud} memory={String(props.memory.default)} machine={placement(props)} market={market()} />}
      <LockedVariables variables={egg.variables.filter((variable) => !variable.editable)} />
    </ActionForm>
  );
}

/** Name, image, memory and placement of an existing server. */
export function GeneralSettingsForm(props: Required<FormProps>) {
  const { egg, server } = props;
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  return (
    <ActionForm
      action={updateServer}
      groups={generalGroups(t, markets, props)}
      hidden={{ id: server.id, image: fixedImage(egg) }}
      submit={t("form.save")}
      note={t("detail.settingsNote")}
    >
      {/* A placed automatic server keeps its machine, so a new quote would not apply. */}
      {props.cloud && !(server.autoPlaced && server.machineId) && (
        <CloudQuote plan={props.cloud} memory={String(server.memoryMb)} machine={placement(props)} market={market(server)} />
      )}
    </ActionForm>
  );
}

/** The egg variables of an existing server: editable ones as fields, the rest read-only. */
export function GameSettingsForm({ egg, server }: { egg: EggForm; server: ServerView }) {
  const t = useTranslations("servers");
  return (
    <ActionForm action={updateServerVariables} groups={gameGroup(t, egg)} hidden={{ id: server.id }} submit={t("form.save")}>
      <LockedVariables variables={egg.variables.filter((variable) => !variable.editable)} />
    </ActionForm>
  );
}
