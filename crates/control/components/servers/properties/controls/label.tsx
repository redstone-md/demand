import { Lock } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import type { Setting } from "../editor-context";

/** A dot beside what differs from the file. */
export function ChangedMark({ shown }: { shown: boolean }) {
  const t = useTranslations("properties");
  return (
    <span
      role={shown ? "img" : undefined}
      aria-label={shown ? t("changed") : undefined}
      className={cn("size-1.5 shrink-0 scale-0 rounded-full bg-link transition-transform duration-300 ease-[cubic-bezier(0.34,1.8,0.6,1)] motion-reduce:transition-none", shown && "scale-100")}
    />
  );
}

/** A setting's name. The key it has in the file shows on hover, for those who know it. */
export function SettingName({ setting, className }: { setting: Setting; className?: string }) {
  const t = useTranslations("properties");
  return (
    <span className={cn("flex min-w-0 items-center gap-1.5 text-sm font-medium", className)} title={t("code", { key: setting.field.key })}>
      <span className="min-w-0">{setting.label}</span>
      {setting.locked && <Lock className="size-3 shrink-0 text-muted-foreground" aria-hidden="true" />}
      <ChangedMark shown={setting.changed} />
    </span>
  );
}

/** What the setting does, or what is wrong with it. */
export function SettingHint({ setting, warning, children }: { setting: Setting; warning?: string; children?: ReactNode }) {
  const text = setting.error ?? warning ?? children ?? setting.hint;
  if (!text) return null;
  return (
    <span
      id={`${setting.id}-hint`}
      role={setting.error ? "alert" : undefined}
      className={cn("block text-xs leading-snug", setting.error ? "text-danger" : warning ? "text-warning" : "text-muted-foreground")}
    >
      {text}
    </span>
  );
}
