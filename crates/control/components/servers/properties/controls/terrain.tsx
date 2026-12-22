const COLUMNS = 48;
const ROWS = 20;

/** Heights of the ground by world type, drawn from a few waves so every type is known by its outline. */
const GROUND: Record<string, (x: number) => number> = {
  normalWorld: (x) => 8 + Math.sin(x / 5) * 2.2 + Math.sin(x / 2.3 + 1) * 1.1,
  flat: () => 5,
  largeBiomes: (x) => 8 + Math.sin(x / 13 + 0.6) * 4,
  amplified: (x) => 9 + Math.sin(x / 3.1) * 5 + Math.sin(x / 1.7 + 2) * 3.4,
};

export const isTerrain = (type: string) => Object.hasOwn(GROUND, type);

/** A slice through a world: grass on earth on stone, water below its level. */
export function Terrain({ type, className }: { type: string; className?: string }) {
  const ground = GROUND[type] ?? GROUND.normalWorld;
  return (
    <svg viewBox={`0 0 ${COLUMNS} ${ROWS}`} preserveAspectRatio="xMidYMax slice" shapeRendering="crispEdges" className={className} aria-hidden="true">
      <rect width={COLUMNS} height={ROWS} fill="#1d3a55" />
      <rect y={ROWS - 6} width={COLUMNS} height={6} fill="#2f6fa8" />
      <rect x={38} y={3} width={3} height={3} fill="#f6d96b" />
      {Array.from({ length: COLUMNS }, (_, x) => {
        const height = Math.max(2, Math.min(ROWS - 1, Math.round(ground(x))));
        const top = ROWS - height;
        // High ground carries snow, ground under water sand.
        const cover = height > 13 ? "#eef2f6" : height < 6 && type !== "flat" ? "#d9c58a" : "#5aa84a";
        return (
          <g key={x}>
            <rect x={x} y={top} width={1} height={height} fill="#5b6069" />
            <rect x={x} y={top} width={1} height={3} fill="#7a5234" />
            <rect x={x} y={top} width={1} height={1} fill={cover} />
          </g>
        );
      })}
    </svg>
  );
}
