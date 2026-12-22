import { ImageUp, Pickaxe } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import { iconOf, setIcon } from "../draft";
import { useEditor } from "../editor-context";
import { IconDialog } from "./icon-dialog";

/** The picture beside the server, 64 by 64 pixels; a click or a dropped file changes it. */
export function ServerIcon() {
  const t = useTranslations("properties.icon");
  const { saved, draft, edit } = useEditor();
  const [open, setOpen] = useState(false);
  const [file, setFile] = useState<File>();
  const [over, setOver] = useState(false);
  const icon = iconOf(draft, saved);
  return (
    <>
      <button
        type="button"
        aria-label={t("change")}
        title={t("change")}
        onClick={() => {
          setFile(undefined);
          setOpen(true);
        }}
        onDragOver={(event) => {
          event.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault();
          setOver(false);
          const dropped = event.dataTransfer.files[0];
          if (!dropped) return;
          setFile(dropped);
          setOpen(true);
        }}
        className={cn("group relative size-16 shrink-0 cursor-pointer overflow-hidden outline-none focus-visible:ring-2 focus-visible:ring-white", over && "ring-2 ring-link")}
      >
        {icon ? (
          <img src={icon} alt="" width={64} height={64} className="size-16 [image-rendering:pixelated]" />
        ) : (
          <span className="grid size-16 place-items-center bg-black/40 text-white/50">
            <Pickaxe className="size-7" aria-hidden="true" />
          </span>
        )}
        <span className="absolute inset-0 grid place-items-center bg-black/60 text-white opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
          <ImageUp className="size-6" aria-hidden="true" />
        </span>
      </button>
      <IconDialog
        open={open}
        file={file}
        current={icon}
        onClose={() => setOpen(false)}
        onPick={(next) => {
          edit(setIcon(draft, saved, next));
          setOpen(false);
        }}
      />
    </>
  );
}
