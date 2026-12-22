import { useTranslations } from "use-intl";

import { PlayerHead } from "@/components/servers/players/player-head";

interface ChunkMapProps {
  view: number;
  simulation: number;
  name: string;
}

/** A chunk a square around one player: what is seen, and inside it what is alive. The map zooms out as the
 * distance grows. */
export function ChunkMap({ view, simulation, name }: ChunkMapProps) {
  const t = useTranslations("properties.distance");
  const reach = Math.max(view, simulation, 8) + 1.5;
  const square = (distance: number) => {
    const share = ((2 * distance + 1) / (2 * reach)) * 100;
    return { width: `${share}%`, height: `${share}%` };
  };
  const cell = `${100 / (2 * reach)}%`;
  const moves = "absolute top-1/2 left-1/2 -translate-1/2 transition-[width,height] duration-300 ease-out motion-reduce:transition-none";
  return (
    <div role="img" aria-label={`${t("seen")}: ${view}. ${t("active")}: ${simulation}.`} className="relative aspect-square w-full overflow-hidden rounded-xl border bg-console">
      <div style={square(view)} className={`${moves} rounded-[6%] bg-chart-2/15 ring-1 ring-chart-2/60`} />
      <div style={square(simulation)} className={`${moves} rounded-[4%] bg-link/25 ring-1 ring-link/70`} />
      <Grid cells={2 * reach} />
      <div style={{ width: cell, height: cell }} className={`${moves} grid min-h-6 min-w-6 place-items-center`}>
        <PlayerHead name={name} size={24} />
      </div>
      <p className="absolute bottom-2 left-2 flex gap-3 rounded-md bg-console/85 px-2 py-1 text-[0.6875rem] text-console-foreground/80">
        <span className="flex items-center gap-1.5"><i className="size-2 rounded-[2px] bg-link/60" />{t("active")}</span>
        <span className="flex items-center gap-1.5"><i className="size-2 rounded-[2px] bg-chart-2/50" />{t("seen")}</span>
      </p>
    </div>
  );
}

/** Lines between the chunks, with the player's own chunk in the middle. */
function Grid({ cells }: { cells: number }) {
  const step = 100 / cells;
  return (
    <svg className="absolute inset-0 size-full text-console" aria-hidden="true">
      <defs>
        <pattern id="chunk-lines" x={`${50 - step / 2}%`} y={`${50 - step / 2}%`} width={`${step}%`} height={`${step}%`} patternUnits="userSpaceOnUse">
          <path d="M0 0H100M0 0V100" stroke="currentColor" strokeWidth={1} />
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill="url(#chunk-lines)" />
    </svg>
  );
}
