import { ImagePlus, Trash2 } from "lucide-react";
import { useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface PictureFieldProps {
  label: string;
  hint: string;
  url?: string | null;
  /** The most bytes the panel takes; checked here first so that a large picture is not sent for nothing. */
  limit: number;
  logo?: boolean;
  pending?: boolean;
  disabled?: boolean;
  onPick: (file: File) => void;
  onClear: () => void;
}

/** One picture an owner can upload, see and take off. */
export function PictureField({ label, hint, url, limit, logo, pending, disabled, onPick, onClear }: PictureFieldProps) {
  const t = useTranslations("launcher.studio.picture");
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [large, setLarge] = useState(false);
  const pick = (file?: File) => {
    if (input.current) input.current.value = "";
    if (!file) return;
    setLarge(file.size > limit);
    if (file.size <= limit) onPick(file);
  };
  return (
    <div role="group" aria-labelledby={`${id}-label`} className="flex min-w-0 items-center gap-3 rounded-xl border bg-background/40 p-2.5">
      <button
        type="button"
        disabled={pending || disabled}
        aria-label={t(url ? "replace" : "choose", { name: label })}
        aria-describedby={`${id}-hint`}
        onClick={() => input.current?.click()}
        className={cn(
          "grid h-16 shrink-0 place-items-center overflow-hidden rounded-lg border bg-muted text-muted-foreground transition-colors outline-none hover:border-ring hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50",
          logo ? "w-16" : "w-24",
          !url && "border-dashed",
        )}
      >
        {pending ? <CubeSpinner /> : url ? <img src={url} alt="" className={cn("size-full", logo ? "object-contain p-1.5" : "object-cover")} /> : <ImagePlus className="size-5" aria-hidden="true" />}
      </button>
      <div className="grid min-w-0 flex-1 gap-0.5">
        <p id={`${id}-label`} className="text-sm font-medium">
          {label}
        </p>
        <p id={`${id}-hint`} role={large ? "alert" : undefined} className={cn("text-xs", large ? "text-danger" : "text-muted-foreground")}>
          {large ? t("large", { limit: formatBytes(limit, 0) }) : hint}
        </p>
      </div>
      {url && (
        <Button type="button" size="icon" variant="ghost" disabled={pending || disabled} aria-label={t("remove", { name: label })} onClick={onClear}>
          <Trash2 />
        </Button>
      )}
      <input ref={input} type="file" accept="image/png,image/jpeg,image/webp" className="hidden" tabIndex={-1} aria-hidden="true" onChange={(event) => pick(event.target.files?.[0])} />
    </div>
  );
}
