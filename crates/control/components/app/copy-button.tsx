import { Check, Copy } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

interface CopyButtonProps {
  text: string;
  label: string;
  copiedLabel: string;
  /** Shown when the browser refuses clipboard access. */
  failedLabel: string;
  className?: string;
}

/** Copies `text` to the clipboard; the icon turns into a check for a moment. After Origin UI's copy button (21st). */
export function CopyButton({ text, label, copiedLabel, failedLabel, className }: CopyButtonProps) {
  const [copied, setCopied] = useState(false);
  const [failed, setFailed] = useState(false);
  const copy = async () => {
    // The button stays focusable while it shows the check; clicks then do nothing.
    if (copied) return;
    try {
      await navigator.clipboard.writeText(text);
      setFailed(false);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      setFailed(true);
    }
  };
  const status = copied ? copiedLabel : failed ? failedLabel : label;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="icon"
          className={cn("relative shrink-0", className)}
          onClick={copy}
          aria-label={status}
        >
          <Check
            className={cn("text-primary transition-[opacity,scale] motion-reduce:transition-none", copied ? "scale-100 opacity-100" : "scale-0 opacity-0")}
            aria-hidden="true"
          />
          <Copy
            className={cn("absolute transition-[opacity,scale] motion-reduce:transition-none", copied ? "scale-0 opacity-0" : "scale-100 opacity-100")}
            aria-hidden="true"
          />
        </Button>
      </TooltipTrigger>
      <TooltipContent>{status}</TooltipContent>
      <span className="sr-only" aria-live="polite">
        {copied || failed ? status : ""}
      </span>
    </Tooltip>
  );
}
