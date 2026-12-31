import type { Look, Palette } from "@volt/api";
import { Check } from "lucide-react";
import { useId } from "react";
import { useTranslations } from "use-intl";

import { COLORS, PALETTES, samePalette, type PaletteName } from "@/components/launcher/palettes";
import { LookPictures } from "@/components/launcher/look-pictures";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";

const NAMES = Object.keys(PALETTES) as PaletteName[];

interface LookFormProps {
  look: Look;
  onLook: (look: Look) => void;
  /** Pictures apply at once, the rest when the form is saved. */
  onPictures: (look: Look) => void;
}

/** The launcher's title, pictures and colours: a ready set, or each colour on its own. */
export function LookForm({ look, onLook, onPictures }: LookFormProps) {
  const t = useTranslations("launcher.studio.look");
  const id = useId();
  const paint = (palette: Palette) => onLook({ ...look, palette });
  return (
    <div className="grid gap-5">
      <div className="grid gap-2">
        <Label htmlFor={`${id}-name`}>{t("name")}</Label>
        <Input id={`${id}-name`} value={look.name} maxLength={40} required onChange={(event) => onLook({ ...look, name: event.target.value })} />
      </div>
      <LookPictures look={look} onPictures={onPictures} />
      <fieldset className="grid min-w-0 gap-2">
        <legend className="mb-2 text-sm font-medium">{t("sets")}</legend>
        <ul className="grid grid-cols-4 gap-2.5">
          {NAMES.map((name) => {
            const palette = PALETTES[name];
            const active = samePalette(palette, look.palette);
            return (
              <li key={name}>
                <button type="button" aria-pressed={active} onClick={() => paint(palette)} className="group grid w-full min-w-0 gap-1.5 text-left text-xs font-medium outline-none">
                  <span
                    style={{ background: palette.background }}
                    className={cn(
                      "relative flex h-14 items-end gap-1 overflow-hidden rounded-xl border p-2 ring-offset-2 ring-offset-background transition-shadow group-hover:ring-2 group-hover:ring-border group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
                      active && "ring-2 ring-link group-hover:ring-link",
                    )}
                  >
                    <span className="h-3 flex-1 rounded-sm" style={{ background: palette.accent }} />
                    <span className="h-5 flex-1 rounded-sm border" style={{ background: palette.surface, borderColor: palette.border }} />
                    {active && (
                      <span className="absolute top-1.5 right-1.5 grid size-5 place-items-center rounded-full bg-primary text-primary-foreground">
                        <Check className="size-3" aria-hidden="true" />
                      </span>
                    )}
                  </span>
                  <span className="truncate text-muted-foreground group-aria-pressed:text-foreground">{t(`palettes.${name}`)}</span>
                </button>
              </li>
            );
          })}
        </ul>
      </fieldset>
      <fieldset className="min-w-0">
        <legend className="mb-2 text-sm font-medium">{t("own")}</legend>
        <ul className="grid grid-cols-2 gap-2 @lg:grid-cols-3">
          {COLORS.map((color) => (
            <li key={color}>
              <label className="flex cursor-pointer items-center gap-2.5 rounded-xl border bg-background/40 p-2 text-sm transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:bg-accent/40">
                <input type="color" value={look.palette[color]} onChange={(event) => paint({ ...look.palette, [color]: event.target.value })} className="size-7 shrink-0 cursor-pointer rounded-lg border bg-transparent p-0.5 outline-none" />
                <span className="min-w-0 truncate">{t(`colors.${color}`)}</span>
              </label>
            </li>
          ))}
        </ul>
      </fieldset>
    </div>
  );
}
