import { useEffect, useRef } from "react";

/** A part of the body from the front: where it is in the skin, its size, and where it goes on the canvas. */
type Part = [x: number, y: number, width: number, height: number, toX: number, toY: number];

/** The player from the front, drawn from the skin's own pixels, with the cape beside it. */
export function SkinFigure({ skin, slim, cape }: { skin?: string | null; slim: boolean; cape?: string | null }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    let gone = false;
    const load = (url?: string | null) =>
      new Promise<HTMLImageElement | null>((resolve) => {
        if (!url) return resolve(null);
        const image = new Image();
        image.onload = () => resolve(image);
        image.onerror = () => resolve(null);
        image.src = url;
      });
    void Promise.all([load(skin), load(cape)]).then(([worn, back]) => {
      const pen = canvas.current?.getContext("2d");
      if (gone || !pen) return;
      pen.clearRect(0, 0, 30, 32);
      if (worn) drawBody(pen, worn, slim);
      if (back) pen.drawImage(back, 1, 1, 10, 16, 19, 8, 10, 16);
    });
    return () => {
      gone = true;
    };
  }, [skin, slim, cape]);
  return <canvas ref={canvas} width={30} height={32} aria-hidden="true" className="h-40 w-auto [image-rendering:pixelated]" />;
}

function drawBody(pen: CanvasRenderingContext2D, skin: HTMLImageElement, slim: boolean) {
  const arm = slim ? 3 : 4;
  const old = skin.height === 32;
  const left = 4 - arm;
  const inner: Part[] = [
    [8, 8, 8, 8, 4, 0],
    [20, 20, 8, 12, 4, 8],
    [44, 20, arm, 12, left, 8],
    [4, 20, 4, 12, 4, 20],
    old ? [44, 20, arm, 12, 12, 8] : [36, 52, arm, 12, 12, 8],
    old ? [4, 20, 4, 12, 8, 20] : [20, 52, 4, 12, 8, 20],
  ];
  const outer: Part[] = [
    [40, 8, 8, 8, 4, 0],
    [20, 36, 8, 12, 4, 8],
    [44, 36, arm, 12, left, 8],
    [4, 36, 4, 12, 4, 20],
    [52, 52, arm, 12, 12, 8],
    [4, 52, 4, 12, 8, 20],
  ];
  // Files of the old size have a second layer for the head only.
  for (const [x, y, width, height, toX, toY] of [...inner, ...(old ? outer.slice(0, 1) : outer)]) {
    pen.drawImage(skin, x, y, width, height, toX, toY, width, height);
  }
}
