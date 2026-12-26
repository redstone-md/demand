import { createServer, firstServerOptions, type FirstServerForm, type GameChoice, type MachineView } from "@volt/api";
import { useEffect, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { artUrl } from "@/components/games/game-art";
import { ChoiceCards } from "@/components/forms/choice-cards";
import { HiddenInputs } from "@/components/forms/hidden-inputs";
import { useActionForm } from "@/components/forms/use-action-form";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { useWords } from "@/components/games/words";
import { editableSettings, settingField } from "@/components/servers/game/setting-fields";
import { formatMemory, suggestedMemory } from "@/components/servers/memory";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { Footer } from "../footer";
import { Frame, type SceneLook } from "../frame";
import { Glass } from "../stage/cards";

interface NewServerProps {
  game: GameChoice;
  name: string;
  onName: (name: string) => void;
  machines: MachineView[];
  header: ReactNode;
  onBack: () => void;
}

/** Leaves a quarter of a machine to its system and other servers. */
const SHARE = 0.75;
const MIB = 1024 * 1024;

/** A name and what the game insists on; Demand settles the rest, the machine included. */
export function NewServer({ game, name, onName, machines, header, onBack }: NewServerProps) {
  const t = useTranslations("setup.server");
  const message = useActionMessage();
  const [modded, setModded] = useState(false);
  const [options, setOptions] = useState<FirstServerForm | null>(null);
  const [error, setError] = useState<string>();
  const egg = modded && game.modded ? game.modded : game.egg;
  useEffect(() => {
    let current = true;
    setError(undefined);
    firstServerOptions({ egg }).then(
      (answer) => current && setOptions(answer),
      (failure) => current && setError(message(failure)),
    );
    return () => {
      current = false;
    };
  }, [egg]);
  const picture = artUrl({ ...game, seed: game.id }, "banner");
  const scene: SceneLook = { picture: picture ?? "forest", state: options ? "online" : "busy" };
  return (
    <Frame
      id="new-server"
      title={game.name}
      header={header}
      scene={scene}
      stage={
        <Glass className="text-center">
          <p className="truncate text-xl font-semibold @4xl/setup:text-3xl">{name || game.name}</p>
          <p className="mt-1 text-sm text-white/70">{game.name}</p>
        </Glass>
      }
      footer={
        <>
          <Footer onBack={onBack} />
          <Button type="submit" form="first-server" size="lg" disabled={!options} className="ml-auto h-11 min-w-40 @max-md/setup:flex-1">
            {t("submit")}
          </Button>
        </>
      }
    >
      {game.modded && (
        <fieldset data-part="" className="grid gap-2" onChange={(event) => setModded((event.target as unknown as HTMLInputElement).value === "modded")}>
          <legend className="mb-2 text-sm font-medium">{t("mods")}</legend>
          <ChoiceCards
            id="mods"
            name="mods"
            defaultValue={modded ? "modded" : "plain"}
            options={[
              { value: "plain", label: t("plain.title"), hint: t("plain.text") },
              { value: "modded", label: t("modded.title"), hint: t("modded.text") },
            ]}
          />
        </fieldset>
      )}
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      {options ? (
        <ServerFields key={options.egg.id} options={options} game={game} name={name} onName={onName} machines={machines} />
      ) : (
        !error && (
          <p role="status" className="flex items-center gap-3 text-sm text-muted-foreground">
            <CubeSpinner /> {t("loading", { game: game.name })}
          </p>
        )
      )}
    </Frame>
  );
}

function ServerFields({ options, game, name, onName, machines }: { options: FirstServerForm } & Pick<NewServerProps, "game" | "name" | "onName" | "machines">) {
  const t = useTranslations("setup.server");
  const { egg, memory, port } = options;
  const words = useWords();
  const fields = editableSettings(egg).map((variable) => settingField(variable, words));
  // A value only the player has, such as a licence token of the game.
  const missing = fields.filter((field) => field.required && !field.defaultValue);
  const wanted = suggestedMemory(egg, memory);
  const largest = Math.max(0, ...machines.map((machine) => machine.facts.memoryBytes / MIB));
  const room = Math.floor((largest * SHARE) / 512) * 512;
  const gets = largest > 0 ? Math.max(memory.min, Math.min(wanted, room)) : wanted;
  const form = useActionForm(createServer, ["name", "eula", ...missing.map((field) => field.name)]);
  return (
    <form
      id="first-server"
      data-part=""
      action={form.formAction}
      className="grid gap-4"
      onInput={(event) => {
        const input = event.target as HTMLInputElement;
        if (input.name === "name") onName(input.value);
      }}
    >
      <HiddenInputs
        values={{
          egg: egg.id,
          image: egg.images[0]?.reference ?? "",
          memory: String(gets),
          port: String(port),
          machine: "auto",
          wakeOnJoin: "on",
          autoRestart: "on",
          next: "/setup",
          ...Object.fromEntries(fields.filter((field) => !missing.includes(field)).map((field) => [field.name, field.defaultValue ?? ""])),
        }}
      />
      {form.field({ name: "name", label: t("name"), defaultValue: name, autoComplete: "off" })}
      {missing.length > 0 && <p className="text-sm text-muted-foreground">{t("needs")}</p>}
      {missing.map(form.field)}
      {egg.eula && form.field({ name: "eula", label: t("eula"), type: "checkbox", link: { href: "https://aka.ms/MinecraftEULA", label: t("eulaLink") } })}
      <p className="text-sm text-muted-foreground">
        {gets < wanted ? t("tight", { game: game.name, wanted: formatMemory(wanted), has: formatMemory(Math.round(largest / 1024) * 1024) }) : t("memory", { memory: formatMemory(gets) })}
      </p>
      {form.status}
    </form>
  );
}
