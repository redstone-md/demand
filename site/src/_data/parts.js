/** Parts of the console's screenshot that the notes beside it speak of, in its pixels: [x, y, width, height]. */
const boxes = {
  tabs: [388, 316, 1558, 66],
  address: [2352 - 784, 408, 376, 56],
  load: [1568, 508, 376, 188],
  people: [1568, 824, 376, 280],
};
const TOP = 80;
const HEIGHT = 1170;
const notes = { tabs: 118, address: 400, load: 660, people: 930 };

export default Object.fromEntries(
  Object.entries(boxes).map(([name, [x, y, width, height]]) => [
    name,
    { hole: `M${x} ${y}v${height}h${width}v-${height}z`, row: y + Math.min(height / 2, 60), note: notes[name] + 18, top: ((notes[name] - TOP) / HEIGHT) * 100 },
  ]),
);
