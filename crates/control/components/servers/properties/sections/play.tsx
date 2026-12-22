import { useTranslations } from "use-intl";

import { MovedNote } from "../controls/moved-note";
import { NumberSlider, range } from "../controls/number-slider";
import { OptionCards } from "../controls/option-cards";
import { Tile } from "../controls/tile";
import { ToggleTile } from "../controls/toggle-tile";
import { useSetting } from "../editor-context";

const PROTECTION = [...range(0, 32), ...range(48, 128, 16), 256];
const IDLE = [...range(0, 15), 20, 30, 45, 60, 90, 120];
const RULES = ["hardcore", "pvp", "allow-flight", "force-gamemode", "enable-command-block"];

/** How the game is played: difficulty, mode and rules. */
export function PlaySection() {
  const t = useTranslations("properties");
  const hardcore = useSetting("hardcore");
  return (
    <div className="grid gap-3.5">
      <Tile className="gap-4">
        <OptionCards name="difficulty" locked={hardcore.on ? t("play.locked") : undefined} />
        <OptionCards name="gamemode" />
      </Tile>
      <Tile>
        <div className="grid gap-2.5 @md:grid-cols-2 @3xl:grid-cols-3">
          {RULES.map((name) => (
            <ToggleTile key={name} name={name} tone={name === "hardcore" ? "warning" : "default"} />
          ))}
        </div>
        <MovedNote keys={RULES} />
        <div className="grid gap-x-8 gap-y-4 pt-1 @2xl:grid-cols-2">
          <NumberSlider name="spawn-protection" stops={PROTECTION} format={(count) => (count === 0 ? t("play.spawnOff") : t("play.blocks", { count }))} />
          <NumberSlider name="player-idle-timeout" stops={IDLE} format={(count) => (count === 0 ? t("play.never") : t("play.minutes", { count }))} />
        </div>
      </Tile>
    </div>
  );
}
