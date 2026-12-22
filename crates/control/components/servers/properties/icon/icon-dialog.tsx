import { ImageUp, Trash2 } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Slider } from "@/components/ui/slider";
import { cn } from "@/lib/utils";

import { useEditor } from "../editor-context";
import { cutIcon, fit, openPicture, START, type Crop } from "./crop";

/** Pixels a side of the cutting frame on the screen. */
const FRAME = 256;
/** How far an arrow key moves the picture, in frames. */
const STEPS: Record<string, [number, number]> = { ArrowLeft: [-0.02, 0], ArrowRight: [0.02, 0], ArrowUp: [0, -0.02], ArrowDown: [0, 0.02] };

interface IconDialogProps {
  open: boolean;
  /** A picture dropped on the icon, to start with. */
  file?: File;
  current?: string;
  onClose: () => void;
  /** The new icon as a data URL, `null` for none. */
  onPick: (icon: string | null) => void;
}

/** Chooses a picture and cuts a square out of it: drag moves it, the slider or the wheel zooms. */
export function IconDialog({ open, file, current, onClose, onPick }: IconDialogProps) {
  const t = useTranslations("properties.icon");
  const { server } = useEditor();
  const [picture, setPicture] = useState<HTMLImageElement>();
  const [crop, setCrop] = useState<Crop>(START);
  const [failed, setFailed] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const grip = useRef<{ x: number; y: number } | null>(null);

  /** Counts the pictures asked for: one that opens late must not replace a later one. */
  const asked = useRef(0);

  const clear = useCallback(() => {
    asked.current++;
    setPicture(undefined);
    setFailed(false);
  }, []);
  const load = useCallback(
    async (source: Blob | string) => {
      clear();
      const turn = asked.current;
      const next = await openPicture(source).catch(() => undefined);
      if (turn !== asked.current) return;
      setPicture(next);
      setCrop(START);
      setFailed(!next);
    },
    [clear],
  );
  useEffect(() => {
    clear();
    if (open && file) void load(file);
  }, [open, file, clear, load]);

  const pan = (x: number, y: number) => picture && setCrop((was) => fit(picture, { ...was, x: was.x + x, y: was.y + y }));
  const nudge = (event: KeyboardEvent) => {
    const step = STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    pan(...step);
  };
  const move = (event: PointerEvent) => {
    if (!grip.current) return;
    const [x, y] = [event.clientX - grip.current.x, event.clientY - grip.current.y];
    grip.current = { x: event.clientX, y: event.clientY };
    pan(x / FRAME, y / FRAME);
  };
  const zoom = (value: number) => picture && setCrop((was) => fit(picture, { ...was, zoom: Math.min(6, Math.max(1, value)) }));
  const own = server.art.iconUrl;
  const side = picture && Math.min(picture.naturalWidth, picture.naturalHeight);
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t("title")}</DialogTitle>
          <DialogDescription>{t("text")}</DialogDescription>
        </DialogHeader>
        {picture && side ? (
          <div className="grid justify-items-center gap-4">
            <div className="flex items-end gap-5">
              <div
                data-vaul-no-drag
                data-no-drag
                role="group"
                tabIndex={0}
                aria-label={t("frame")}
                onKeyDown={nudge}
                onPointerDown={(event) => {
                  event.currentTarget.setPointerCapture(event.pointerId);
                  grip.current = { x: event.clientX, y: event.clientY };
                }}
                onPointerMove={move}
                onPointerUp={() => (grip.current = null)}
                onPointerCancel={() => (grip.current = null)}
                onWheel={(event) => zoom(crop.zoom * (event.deltaY < 0 ? 1.08 : 0.92))}
                style={{ width: FRAME, height: FRAME }}
                className="relative cursor-grab touch-none overflow-hidden rounded-xl border bg-console outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 active:cursor-grabbing"
              >
                <img
                  src={picture.src}
                  alt=""
                  draggable={false}
                  className={cn("absolute max-w-none select-none", side < 128 && "[image-rendering:pixelated]")}
                  style={{
                    width: (picture.naturalWidth / side) * FRAME * crop.zoom,
                    height: (picture.naturalHeight / side) * FRAME * crop.zoom,
                    left: FRAME / 2 + (crop.x - (picture.naturalWidth / side) * crop.zoom * 0.5) * FRAME,
                    top: FRAME / 2 + (crop.y - (picture.naturalHeight / side) * crop.zoom * 0.5) * FRAME,
                  }}
                />
              </div>
              <img src={cutIcon(picture, crop)} alt="" width={64} height={64} className="size-16 rounded-md border max-[24rem]:hidden" />
            </div>
            <label className="flex w-full max-w-xs items-center gap-3 text-sm text-muted-foreground">
              <span className="shrink-0">{t("zoom")}</span>
              <Slider aria-label={t("zoom")} min={1} max={6} step={0.05} value={[crop.zoom]} onValueChange={([value]) => zoom(value)} />
            </label>
          </div>
        ) : (
          <button
            type="button"
            onClick={() => input.current?.click()}
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.preventDefault();
              if (event.dataTransfer.files[0]) void load(event.dataTransfer.files[0]);
            }}
            className="grid min-h-44 place-items-center content-center gap-3 rounded-xl border border-dashed bg-muted/30 p-6 text-sm text-muted-foreground transition-colors outline-none hover:border-link/60 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
          >
            {current ? <img src={current} alt="" className="size-16 [image-rendering:pixelated]" /> : <ImageUp className="size-8" aria-hidden="true" />}
            {t("drop")}
          </button>
        )}
        {failed && <p role="alert" className="text-sm text-danger">{t("unreadable")}</p>}
        <div className="flex flex-wrap gap-2">
          {picture && (
            <Button type="button" size="sm" variant="outline" onClick={() => input.current?.click()}>
              <ImageUp /> {t("choose")}
            </Button>
          )}
          {own && (
            <Button type="button" size="sm" variant="outline" onClick={() => void load(own)}>
              <img src={own} alt="" className="size-4 rounded-sm" /> {t("own")}
            </Button>
          )}
          {current && !picture && (
            <Button type="button" size="sm" variant="ghost" className="text-danger" onClick={() => onPick(null)}>
              <Trash2 /> {t("remove")}
            </Button>
          )}
        </div>
        <input
          ref={input}
          type="file"
          accept="image/*"
          className="hidden"
          tabIndex={-1}
          aria-hidden="true"
          onChange={(event) => {
            if (event.target.files?.[0]) void load(event.target.files[0]);
            event.target.value = "";
          }}
        />
        <DialogFooter>
          <Button type="button" variant="outline" onClick={onClose}>
            {t("cancel")}
          </Button>
          <Button type="button" disabled={!picture} onClick={() => picture && onPick(cutIcon(picture, crop))}>
            {t("apply")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
