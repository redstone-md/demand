import type { ReactNode } from "react";

import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

import { useSetting } from "../editor-context";
import { iconFor } from "./icons";
import { SettingHint, SettingName } from "./label";

interface ToggleTileProps {
  name: string;
  /** What the current choice means, instead of the general hint. */
  children?: ReactNode;
  /** On is the unusual or risky state. */
  tone?: "default" | "warning";
  className?: string;
}

/** A switch as a tile that lights up while it is on. Nothing for a key this version does not have. */
export function ToggleTile({ name, children, tone = "default", className }: ToggleTileProps) {
  const setting = useSetting(name);
  const { id, on, locked, absent, set } = setting;
  if (absent) return null;
  const Icon = iconFor(name);
  const lit = tone === "warning" ? "bg-warning/15 text-warning" : "bg-primary/25 text-link";
  return (
    <label
      htmlFor={id}
      className={cn(
        "group flex min-w-0 cursor-pointer items-start gap-3 rounded-xl border bg-background/40 p-3 transition-[background-color,border-color,scale] duration-200 hover:border-foreground/20 active:scale-[0.99] motion-reduce:transition-none",
        on && (tone === "warning" ? "border-warning/30 bg-warning/5" : "border-primary/60 bg-primary/10"),
        locked && "cursor-not-allowed opacity-60",
        className,
      )}
    >
      <span className={cn("grid size-8 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground transition-colors duration-200", on && lit)}>
        <Icon className="size-4" aria-hidden="true" />
      </span>
      <span className="min-w-0 flex-1 space-y-0.5">
        <SettingName setting={setting} />
        <SettingHint setting={setting}>{children}</SettingHint>
      </span>
      <Switch id={id} checked={on} disabled={locked} onCheckedChange={set} aria-describedby={`${id}-hint`} className="mt-1" />
    </label>
  );
}
