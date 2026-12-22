/**
 * A canvas for one drawing, laid over `host`. A context given back is gone for its canvas, so an effect that runs
 * again needs a new one. It stays invisible until the drawing shows itself.
 */
export function layCanvas(host: HTMLElement, className: string): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.className = `absolute inset-0 size-full opacity-0 transition-opacity duration-500 motion-reduce:transition-none ${className}`;
  host.append(canvas);
  return canvas;
}
