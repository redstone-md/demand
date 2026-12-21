import { createServer } from "@volt/api";
import { Flag, Gamepad2, MemoryStick, PenLine, Server } from "lucide-react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { useMarketOptions } from "@/components/clouds/market";
import { FIELDS_PER_STEP, StepForm, type FormStep } from "@/components/forms/step-form";
import type { Field } from "@/components/forms/use-action-form";
import { suggestedMemory } from "@/components/servers/memory";
import { fixedImage, gameFields, generalGroups, market, placement, type ServerFormProps } from "@/components/servers/server-form";
import { ServerPreview } from "@/components/servers/server-preview";

/** More machines than this are a select. */
const MAX_CARDS = 5;
const VERSION = /VERSION/i;

/** `items` in parts of at most `size`, as even as they come, so no part is left with one field. */
function parts<T>(items: T[], size: number): T[][] {
  const count = Math.ceil(items.length / size);
  const each = Math.ceil(items.length / count);
  return Array.from({ length: count }, (_, index) => items.slice(index * each, (index + 1) * each));
}

/** The machine as cards while there are few; a new server always has a place, so "none" is left out. */
function machineCards(field: Field): Field {
  const options = (field.options ?? []).filter((option) => option.value !== "");
  if (options.length === 0) return field;
  return { ...field, options, type: options.length <= MAX_CARDS ? "cards" : undefined, wide: true };
}

/** A new server step by step: its name, memory, game settings and place, with a preview beside. */
export function NewServerForm(props: Omit<ServerFormProps, "server"> & { owner: string }) {
  const { egg, owner, cloud, machines, idle } = props;
  const t = useTranslations("servers");
  const markets = useMarketOptions()();
  const memory = String(suggestedMemory(egg.name, props.memory));
  const general = new Map(generalGroups(t, markets, props).flatMap((group) => group.fields.map((field): [string, Field] => [field.name, field])));
  const take = (name: string): Field[] => {
    const field = general.get(name);
    general.delete(name);
    return field ? [field] : [];
  };
  const [name, eula, amount, image] = [take("name"), take("eula"), take("memory"), take("image")];
  const variables = gameFields(egg);
  const version = variables.filter((field) => VERSION.test(field.name));
  const settings = [...image, ...variables.filter((field) => !VERSION.test(field.name))];
  const start = placement(props);
  const step = (id: string) => ({ id, mark: id, title: t(`new.steps.${id}.title` as "new.steps.name.title"), lead: t(`new.steps.${id}.lead` as "new.steps.name.lead") });
  const steps: FormStep[] = [
    { ...step("name"), icon: PenLine, fields: [...name, ...version], columns: 1 },
    { ...step("memory"), icon: MemoryStick, fields: amount.map((field) => ({ ...field, defaultValue: memory })), columns: 1 },
    ...parts(settings, FIELDS_PER_STEP).map((fields, index) => ({ ...step("game"), id: `game-${index}`, icon: Gamepad2, fields })),
    // Whatever else a server has, such as its machine, port and sleep.
    {
      ...step("place"),
      icon: Server,
      fields: [...general.values()].map((field) => (field.name === "machine" ? machineCards(field) : field)),
    },
    {
      ...step("ready"),
      icon: Flag,
      fields: eula,
      columns: 1,
      content: cloud && <CloudQuote plan={cloud} memory={memory} machine={start} market={market()} />,
    },
  ];
  const marks = [
    { id: "pick", label: t("new.steps.pick"), href: "/servers/new" },
    ...["name", "memory", "game", "place", "ready"]
      .filter((id) => steps.some((item) => item.mark === id))
      .map((id) => ({ id, label: t(`new.steps.${id}.label` as "new.steps.name.label") })),
  ];
  return (
    <StepForm
      action={createServer}
      steps={steps}
      marks={marks}
      hidden={{ egg: egg.id, image: fixedImage(egg), owner }}
      submit={t("form.create")}
      skip={t("new.skip")}
      aside={<ServerPreview egg={egg} machines={machines} cloud={cloud} initial={{ name: egg.name, memory, machine: start, idleAfter: String(idle.default), market: market() }} />}
    />
  );
}

