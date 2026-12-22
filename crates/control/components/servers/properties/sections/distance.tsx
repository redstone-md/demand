import { useTranslations } from "use-intl";

import { Ticker } from "@/components/motion/ticker";
import { cn } from "@/lib/utils";

import { ChunkMap } from "../controls/chunk-map";
import { NumberSlider, range } from "../controls/number-slider";
import { Tile } from "../controls/tile";
import { useEditor, useSetting } from "../editor-context";

const CHUNKS = range(3, 32);
const SHARE = [10, 25, 50, 75, 100, 125, 150, 200, 300, 500];
const PAUSE = [-1, 10, 30, 60, 120, 300, 600, 1800, 3600];
const LOADS = ["light", "balanced", "heavy", "extreme"] as const;
/** Work above which the next level starts. */
const LIMITS = [350, 700, 1500];
const BARS = ["bg-link", "bg-link", "bg-warning", "bg-danger"];

const area = (distance: number) => (2 * distance + 1) ** 2;

/** Sent chunks cost memory and traffic, active ones processor time, which runs out first. */
const loadOf = (view: number, simulation: number) => {
  const work = area(view) * 0.35 + area(Math.min(simulation, view));
  return LIMITS.filter((limit) => work > limit).length;
};

/** How far players see and how far the world is alive, drawn around one player. */
export function DistanceSection() {
  const t = useTranslations("properties");
  const { server } = useEditor();
  const view = useSetting("view-distance");
  const simulation = useSetting("simulation-distance");
  const slots = useSetting("max-players");
  // A number the game would refuse is not drawn as such.
  const seen = Math.min(CHUNKS[CHUNKS.length - 1], Math.max(CHUNKS[0], view.number));
  // Versions without the second key simulate all they send.
  const active = simulation.absent ? seen : Math.min(CHUNKS[CHUNKS.length - 1], Math.max(CHUNKS[0], simulation.number));
  const load = loadOf(seen, active);
  const seconds = (count: number) => (count <= 0 ? t("distance.never") : t("distance.seconds", { count }));
  return (
    <Tile title={t("distance.title")} text={t("distance.text")} className="gap-4">
      <div className="grid gap-x-7 gap-y-5 @2xl:grid-cols-[minmax(0,20rem)_minmax(0,1fr)]">
        <div className="grid content-start gap-3 @max-2xl:mx-auto @max-2xl:w-full @max-2xl:max-w-72">
          <ChunkMap view={seen} simulation={active} name={server.players?.names[0] ?? ".steve"} />
        </div>
        <div className="grid content-start gap-4">
          <NumberSlider name="view-distance" stops={CHUNKS} format={(count) => t("distance.chunks", { count })} />
          <NumberSlider
            name="simulation-distance"
            stops={CHUNKS}
            format={(count) => t("distance.chunks", { count })}
            warning={simulation.number > view.number ? t("warnings.simulation") : undefined}
          />
          <div className="grid gap-2.5 rounded-xl border bg-background/40 p-3.5">
            <div className="flex items-center justify-between gap-3 text-sm">
              <span className="font-medium">
                {t("distance.load")}: {t(`distance.loads.${LOADS[load]}`)}
              </span>
              <span className="flex gap-1" aria-hidden="true">
                {LOADS.map((level, index) => (
                  <i key={level} className={cn("h-1.5 w-7 rounded-full bg-muted transition-colors duration-300", index <= load && BARS[load])} />
                ))}
              </span>
            </div>
            <p className="text-xs leading-relaxed text-muted-foreground">{t(`distance.advice.${LOADS[load]}`)}</p>
            <p className="text-xs text-muted-foreground tabular-nums">
              <b className="text-sm font-semibold text-foreground"><Ticker value={String(area(seen))} /></b> {t("distance.perPlayer")} ·{" "}
              <b className="text-sm font-semibold text-foreground"><Ticker value={String(area(seen) * Math.max(1, slots.number))} /></b>{" "}
              {t("distance.allPlayers", { count: slots.number })}
            </p>
          </div>
        </div>
      </div>
      <div className="grid gap-x-8 gap-y-4 border-t pt-4 empty:hidden @2xl:grid-cols-2">
        <NumberSlider name="entity-broadcast-range-percentage" stops={SHARE} format={(share) => `${share}%`} />
        <NumberSlider name="pause-when-empty-seconds" stops={PAUSE} format={seconds} />
      </div>
    </Tile>
  );
}
