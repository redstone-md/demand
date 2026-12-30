import { createServer, type VariableField } from "@volt/api";
import { Flag, Gamepad2, MemoryStick, PenLine, Server } from "lucide-react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { useMarketOptions } from "@/components/clouds/market";
import { FIELDS_PER_STEP, StepForm, type FormStep } from "@/components/forms/step-form";
import type { Field } from "@/components/forms/use-action-form";
import { useWords } from "@/components/games/words";
import { asksFirst, editableSettings, settingField } from "@/components/servers/game/setting-fields";
import { suggestedMemory } from "@/components/servers/memory";
import { fixedImage, generalGroups, market, placement, type ServerFormProps } from "@/components/servers/server-form";
import { ServerPreview } from "@/components/servers/server-preview";
import { useNewServerMarks, type NewServerStep } from "@/components/servers/use-new-server-marks";

/** More machines than this are a select. */
const MAX_CARDS = 5;
const VERSION = /VERSION/i;
/** Steps of game settings; whatever is left keeps its default until the server's own page. */
const GAME_STEPS = 2;

/** `items` in parts of at most `size`, as even as they come, so no part is left with one field. */
function parts<T>(items: T[], size: number): T[][] {
  const count = Math.ceil(items.length / size);
  const each = Math.ceil(items.length / count);
  return Array.from({ length: count }, (_, index) => items.slice(index * each, (index + 1) * each));
}

/** The machine as cards while there are few. */
function machineCards(field: Field): Field {
  return { ...field, type: (field.options?.length ?? 0) <= MAX_CARDS ? "cards" : undefined, wide: true };
}

/** A new server step by step: its name, memory, game settings and place, with a preview beside. */
export function NewServerForm(props: Omit<ServerFormProps, "server"> & { owner: string }) {
  const { egg, owner, cloud, machines, idle } = props;
  const t = useTranslations("servers");
  const words = useWords();
  const markets = useMarketOptions()();
  const memory = String(suggestedMemory(egg, props.memory));
  const general = new Map(generalGroups(t, markets, props).flatMap((group) => group.fields.map((field): [string, Field] => [field.name, field])));
  const take = (name: string): Field[] => {
    const field = general.get(name);
    general.delete(name);
    return field ? [field] : [];
  };
  const [name, eula, amount, image] = [take("name"), take("eula"), take("memory"), take("image")];
  const variables = editableSettings(egg);
  const versions = variables.filter((variable) => VERSION.test(variable.field)).slice(0, 2);
  // First what the server cannot start without, then the everyday settings in their order.
  const missing = (variable: VariableField) => variable.required && !variable.value;
  const asked = variables.filter((variable) => asksFirst(variable) && !versions.includes(variable)).sort((one, other) => Number(missing(other)) - Number(missing(one)));
  const chosen = asked.slice(0, Math.max(FIELDS_PER_STEP * GAME_STEPS - image.length, asked.filter(missing).length));
  const kept = variables.filter((variable) => !chosen.includes(variable) && !versions.includes(variable));
  const version = versions.map((variable) => settingField(variable, words));
  const settings = [...chosen.map((variable) => settingField(variable, words)), ...image];
  const start = placement({});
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
  const marks = useNewServerMarks(egg.family, steps.map((item) => item.mark as NewServerStep));
  return (
    <StepForm
      action={createServer}
      steps={steps}
      marks={marks}
      hidden={{ egg: egg.id, image: fixedImage(egg), owner, portShown: String(props.ports.default), ...Object.fromEntries(kept.map((variable) => [variable.field, variable.value])) }}
      submit={t("form.create")}
      skip={t("new.skip")}
      aside={<ServerPreview egg={egg} machines={machines} cloud={cloud} initial={{ name: egg.name, memory, machine: start, idleAfter: String(idle.default), market: market() }} />}
    />
  );
}

