import { useId } from "react";
import { useTranslations } from "use-intl";

import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";

/** How the server stands towards a switch of its saves. */
export interface PlayState {
  /** It runs, so a switch restarts it. */
  running: boolean;
  /** The viewer may stop and start it. */
  power: boolean;
  /** Who would be disconnected. */
  players: number;
}

interface PlayNowProps {
  label: string;
  state: PlayState;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

/** The choice to switch to a save as soon as it is there; off for those who may not restart a running server. */
export function PlayNow({ label, state, checked, onChange }: PlayNowProps) {
  const t = useTranslations("saves.switch");
  const id = useId();
  const allowed = !state.running || state.power;
  return (
    <div className="flex items-start gap-3 rounded-xl border bg-muted/30 px-4 py-3">
      <Switch id={id} checked={checked && allowed} disabled={!allowed} onCheckedChange={onChange} className="mt-0.5" />
      <div className="grid min-w-0 gap-0.5">
        <Label htmlFor={id}>{label}</Label>
        {state.running && (
          <p className="text-xs text-muted-foreground">
            {!state.power ? t("noPower") : state.players > 0 ? t("players", { count: state.players }) : t("willRestart")}
          </p>
        )}
      </div>
    </div>
  );
}
