import type { LauncherView } from "@volt/api";
import { useId } from "react";
import { useTranslations } from "use-intl";

import { Checkbox } from "@/components/ui/checkbox";

const KINDS = ["ownMods", "ownResourcePacks", "ownShaders"] as const;

interface OwnFilesProps {
  view: LauncherView;
  disabled: boolean;
  onChange: (change: Partial<Pick<LauncherView, (typeof KINDS)[number]>>) => void;
}

/** What players may add to their game besides the server's files. */
export function OwnFiles({ view, disabled, onChange }: OwnFilesProps) {
  const t = useTranslations("launcher.settings");
  const id = useId();
  return (
    <div role="group" aria-labelledby={`${id}-title`} aria-describedby={`${id}-hint`} className="grid min-w-0 gap-2.5">
      <div className="grid gap-0.5">
        <p id={`${id}-title`} className="text-sm leading-none font-medium">
          {t("own")}
        </p>
        <p id={`${id}-hint`} className="text-xs text-muted-foreground">
          {t("ownHint")}
        </p>
      </div>
      <div className="grid gap-2 @md:grid-cols-[repeat(3,auto)]">
        {KINDS.map((kind) => (
          <label
            key={kind}
            className="flex h-11 min-w-0 cursor-pointer items-center gap-2.5 rounded-xl border bg-background/40 px-3 text-sm transition-colors has-data-[state=checked]:border-primary/50 has-data-[state=checked]:bg-primary/10"
          >
            <Checkbox checked={view[kind]} disabled={disabled} onCheckedChange={(on) => onChange({ [kind]: on === true })} />
            <span className="truncate">{t(kind)}</span>
          </label>
        ))}
      </div>
    </div>
  );
}
