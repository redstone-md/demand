import { FileArchive, UploadCloud } from "lucide-react";
import { useRef } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { cn } from "@/lib/utils";

interface FileDropProps {
  /** The ending of accepted files, without the dot; the caller still checks what it gets. */
  ending: string;
  file: File | null;
  onPick: (file: File) => void;
  /** Bytes sent so far; `null` while nothing is sent. */
  sent: number | null;
  /** The file is sent and something else goes on with it. */
  working?: boolean;
  className?: string;
}

/** A place to drop one file or pick it; then the file with its progress. */
export function FileDrop({ ending, file, onPick, sent, working = false, className }: FileDropProps) {
  const t = useTranslations("common.file");
  const picker = useRef<HTMLInputElement>(null);
  const pending = sent !== null || working;
  return (
    <>
      <input
        ref={picker}
        type="file"
        accept={`.${ending}`}
        className="hidden"
        tabIndex={-1}
        aria-hidden="true"
        onChange={(event) => {
          const picked = event.target.files?.[0];
          if (picked) onPick(picked);
          // Reset so the same file can be picked again.
          event.target.value = "";
        }}
      />
      {file ? (
        <div className="grid min-w-0 gap-3 rounded-xl border bg-muted/30 p-4">
          <div className="flex min-w-0 items-center gap-3">
            <FileArchive className="size-5 shrink-0 text-link" aria-hidden="true" />
            <div className="min-w-0 flex-1">
              <p className="truncate text-sm font-medium">{file.name}</p>
              <p role="status" className="text-xs text-muted-foreground tabular-nums">
                {sent === null ? formatBytes(file.size) : t("uploading", { done: formatBytes(sent), total: formatBytes(file.size) })}
              </p>
            </div>
            {!pending && (
              <Button type="button" size="sm" variant="ghost" onClick={() => picker.current?.click()}>
                {t("change")}
              </Button>
            )}
          </div>
          {pending && <Progress value={working ? 100 : ((sent ?? 0) / Math.max(file.size, 1)) * 100} aria-label={file.name} />}
        </div>
      ) : (
        <button
          type="button"
          onClick={() => picker.current?.click()}
          onDragOver={(event) => event.preventDefault()}
          onDrop={(event) => {
            event.preventDefault();
            event.stopPropagation();
            const dropped = event.dataTransfer.files[0];
            if (dropped) onPick(dropped);
          }}
          className={cn(
            "grid w-full justify-items-center gap-1.5 rounded-xl border-2 border-dashed px-4 py-8 text-sm transition-colors outline-none hover:border-primary/60 focus-visible:ring-[3px] focus-visible:ring-ring/50",
            className,
          )}
        >
          <UploadCloud className="mb-1 size-8 text-muted-foreground" aria-hidden="true" />
          <span className="font-medium">{t("pick")}</span>
          <span className="text-muted-foreground max-lg:hidden">{t("drop")}</span>
        </button>
      )}
    </>
  );
}
