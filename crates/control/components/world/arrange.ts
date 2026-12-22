import { randomFrom } from "./terrain";

/** Cubes from the middle of one island to the next. */
export const WIDTH = 20;
const HEIGHT = 20;

/** Seats islands in the grid that lets them be largest in a frame of this shape, loosened so it does not read as one. */
export function arrange(ids: string[], aspect: number, field: number): { seats: [number, number, number][]; distance: number } {
  const count = Math.max(1, ids.length);
  let best = { columns: 1, rows: count, tall: Infinity };
  for (let columns = 1; columns <= count; columns++) {
    const rows = Math.ceil(count / columns);
    const tall = Math.max(rows * HEIGHT + 2, (columns * WIDTH + 3 + (rows > 1 && columns > 1 ? 3 : 0)) / aspect);
    if (tall < best.tall) best = { columns, rows, tall };
  }
  const { columns, rows, tall } = best;
  const seats = ids.map((id, index): [number, number, number] => {
    const row = Math.floor(index / columns);
    const inRow = Math.min(columns, count - row * columns);
    const column = index - row * columns - (inRow - 1) / 2;
    const random = randomFrom(id);
    const loose = count > 1 ? 1 : 0;
    const shift = rows > 1 && inRow === columns && columns > 1 ? (row % 2 ? 2 : -2) : 0;
    return [column * WIDTH + shift + (random() - 0.5) * 2 * loose, ((rows - 1) / 2 - row) * HEIGHT + 1.2 + (random() - 0.5) * 3.5 * loose, (random() - 0.5) * 8 * loose];
  });
  return { seats, distance: tall / 2 / Math.tan((field * Math.PI) / 360) + 5 };
}
