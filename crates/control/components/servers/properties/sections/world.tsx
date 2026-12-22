import { Dices } from "lucide-react";
import { useFormatter, useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";

import { MovedNote } from "../controls/moved-note";
import { NumberSlider } from "../controls/number-slider";
import { OptionCards } from "../controls/option-cards";
import { TextSetting } from "../controls/text-setting";
import { Tile } from "../controls/tile";
import { ToggleTile } from "../controls/toggle-tile";
import { useSetting } from "../editor-context";

const LIFE = ["generate-structures", "allow-nether", "spawn-monsters", "spawn-animals", "spawn-npcs"];
const LARGEST = 29999984;
const BORDERS = [500, 1000, 2500, 5000, 10000, 25000, 50000, 100000, 1000000, 10000000, LARGEST];

/** A random signed 64-bit seed, as the game would pick one. */
function randomSeed() {
  const value = new BigInt64Array(1);
  crypto.getRandomValues(value);
  return value[0].toString();
}

/** What a new world grows from, and what lives in it. */
export function WorldSection() {
  const t = useTranslations("properties");
  const format = useFormatter();
  const seed = useSetting("level-seed");
  const span = (radius: number) =>
    radius >= LARGEST ? t("world.sizeMax") : t("world.span", { km: format.number((radius * 2) / 1000, { maximumFractionDigits: 1 }) });
  return (
    <div className="grid gap-3.5">
      <Tile label={t("world.title")} className="gap-4">
        <div className="grid gap-4 @xl:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)]">
          <TextSetting name="level-seed" placeholder={t("seedRandom")}>
            <Button type="button" variant="outline" size="icon" onClick={() => seed.set(randomSeed())} disabled={seed.locked} aria-label={t("random")} title={t("random")} className="group">
              <Dices className="transition-transform duration-500 group-active:rotate-180 motion-reduce:transition-none" />
            </Button>
          </TextSetting>
          <TextSetting name="level-name" />
        </div>
        <OptionCards name="level-type" />
      </Tile>
      <Tile title={t("world.life")}>
        <div className="grid gap-2.5 @md:grid-cols-2 @3xl:grid-cols-3">
          {LIFE.map((name) => (
            <ToggleTile key={name} name={name} />
          ))}
        </div>
        <MovedNote keys={LIFE} />
        <NumberSlider name="max-world-size" stops={BORDERS} format={span} />
      </Tile>
    </div>
  );
}
