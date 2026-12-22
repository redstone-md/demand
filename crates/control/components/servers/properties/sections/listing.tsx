import { useTranslations } from "use-intl";

import { NumberSlider, range } from "../controls/number-slider";
import { Tile } from "../controls/tile";
import { ToggleTile } from "../controls/toggle-tile";
import { ServerEntry } from "../motd/server-entry";
import { Presets } from "../presets/presets";

const SLOTS = [...range(1, 20), ...range(25, 100, 5), 150, 200, 300, 500];

/** What players see before they join, and the styles to start from. */
export function ListingSection() {
  const t = useTranslations("properties");
  return (
    <div className="grid gap-3.5">
      <Tile label={t("listing.title")}>
        <ServerEntry />
      </Tile>
      <div className="grid gap-3.5 @3xl:grid-cols-2">
        <Tile className="gap-3">
          <NumberSlider name="max-players" stops={SLOTS} />
          <ToggleTile name="enable-status" />
          <ToggleTile name="hide-online-players" />
        </Tile>
        <Presets />
      </div>
    </div>
  );
}
