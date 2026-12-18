import type { Capability, ServerOption } from "@volt/api";
import { useTranslations } from "use-intl";

import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";

import { CAPABILITIES, PRESETS, isOwnership, type RightsValue } from "./rights";

interface RightsPickerProps {
  value: RightsValue;
  onChange: (value: RightsValue) => void;
  servers: ServerOption[];
  /** Whether Owner, Co-owner and member management may be chosen. */
  canGrantOwnership: boolean;
}

/** Presets first; Custom reveals the permission checkboxes. Server choice applies unless the preset is ownership. */
export function RightsPicker({ value, onChange, servers, canGrantOwnership }: RightsPickerProps) {
  const t = useTranslations("team");
  const presets = PRESETS.filter((preset) => canGrantOwnership || !isOwnership(preset));
  const toggle = <T,>(list: T[], item: T, on: boolean) => (on ? [...list, item] : list.filter((x) => x !== item));
  const custom = value.preset === "custom";
  return (
    <div className="grid gap-5">
      <fieldset className="grid gap-2">
        <legend className="mb-2 text-sm font-medium">{t("invite.preset")}</legend>
        <div className="grid gap-2 sm:grid-cols-2">
          {presets.map((preset) => (
            <label
              key={preset}
              className={cn(
                "flex cursor-pointer flex-col gap-1 rounded-xl border p-3 text-sm transition-colors has-[:focus-visible]:ring-[3px] has-[:focus-visible]:ring-ring/50",
                value.preset === preset ? "border-primary bg-primary/10" : "hover:border-primary/50",
              )}
            >
              <input
                type="radio"
                name="preset"
                value={preset}
                checked={value.preset === preset}
                onChange={() => onChange({ ...value, preset })}
                className="sr-only"
              />
              <span className="font-medium">{t(`presets.${preset}.name`)}</span>
              <span className="text-xs text-muted-foreground">{t(`presets.${preset}.text`)}</span>
            </label>
          ))}
        </div>
      </fieldset>
      {custom && (
        <fieldset className="grid gap-2">
          <div className="grid gap-2 sm:grid-cols-2">
            {CAPABILITIES.filter((c) => canGrantOwnership || c.id !== "members.manage").map(({ id, key }) => (
              <CheckRow
                key={id}
                id={`cap-${id}`}
                label={t(`capabilities.${key}`)}
                checked={value.capabilities.includes(id)}
                onChange={(on) =>
                  onChange({
                    ...value,
                    capabilities: toggle<Capability>(value.capabilities, id, on),
                  })
                }
              />
            ))}
          </div>
        </fieldset>
      )}
      {!isOwnership(value.preset) && (
        <fieldset className="grid gap-2">
          <legend className="mb-2 text-sm font-medium">{t("scope.title")}</legend>
          <CheckRow
            id="scope-all"
            label={t("scope.all")}
            checked={value.allServers}
            onChange={(on) => onChange({ ...value, allServers: on })}
          />
          {!value.allServers &&
            (servers.length === 0 ? (
              <p className="text-sm text-muted-foreground">{t("scope.none")}</p>
            ) : (
              <div className="grid max-h-56 gap-2 overflow-y-auto rounded-xl border p-3 sm:grid-cols-2">
                {servers.map((server) => (
                  <CheckRow
                    key={server.id}
                    id={`server-${server.id}`}
                    label={server.name}
                    checked={value.servers.includes(server.id)}
                    onChange={(on) =>
                      onChange({
                        ...value,
                        servers: toggle(value.servers, server.id, on),
                      })
                    }
                  />
                ))}
              </div>
            ))}
        </fieldset>
      )}
    </div>
  );
}

function CheckRow(props: { id: string; label: string; checked: boolean; onChange: (on: boolean) => void }) {
  return (
    <div className="flex items-center gap-2">
      <Checkbox id={props.id} checked={props.checked} onCheckedChange={(state) => props.onChange(state === true)} />
      <Label htmlFor={props.id} className="font-normal">
        {props.label}
      </Label>
    </div>
  );
}
