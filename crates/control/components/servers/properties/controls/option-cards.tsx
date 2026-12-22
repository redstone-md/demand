import { useMessages, useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import { useSetting } from "../editor-context";
import { optionId } from "../schema";
import { SettingHint, SettingName } from "./label";
import { isPicture, PixelArt } from "./pixel-art";
import { isTerrain, Terrain } from "./terrain";

interface OptionCardsProps {
  name: string;
  /** Why the choice has no effect now. */
  locked?: string;
  className?: string;
}

const alike = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** A choice as cards with pictures. A value Demand does not know gets a card of its own, so it is never lost. */
export function OptionCards({ name, locked, className }: OptionCardsProps) {
  const t = useTranslations("properties");
  const { properties: messages } = useMessages();
  const setting = useSetting(name);
  const { field, value, set, id } = setting;
  // Old versions read these without regard to case and wrote some in capitals.
  const has = (options: readonly string[] = []) => options.some((option) => alike(option, value));
  const known = has(field.legacy) ? (field.legacy ?? []) : (field.options ?? []);
  const options = has(known) ? known : [...known, value];
  const disabled = setting.locked || locked !== undefined;
  return (
    <fieldset className={cn("min-w-0", className)} disabled={disabled}>
      <legend className="mb-1.5 flex w-full flex-wrap items-baseline justify-between gap-x-4">
        <SettingName setting={setting} />
        <SettingHint setting={setting}>{locked}</SettingHint>
      </legend>
      <div className={cn("grid grid-cols-2 gap-2 @2xl:grid-cols-4", disabled && "opacity-60")}>
        {options.map((option) => {
          const message = optionId(option);
          const written = Object.hasOwn(messages.options, message);
          const hint = written ? messages.optionHints[message] : "";
          return (
            <label
              key={option}
              className={cn(
                "group relative flex min-w-0 cursor-pointer overflow-hidden rounded-xl border bg-background/40 transition-[background-color,border-color,scale] duration-200 hover:border-foreground/25 active:scale-[0.98] motion-reduce:transition-none",
                "has-checked:border-link/70 has-checked:bg-primary/15 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50",
                isTerrain(message) ? "flex-col" : "items-center gap-2.5 p-2",
              )}
            >
              <input type="radio" name={id} value={option} checked={alike(option, value)} onChange={() => set(option)} className="peer sr-only" />
              <span
                aria-hidden="true"
                className="block shrink-0 grayscale-70 opacity-70 transition-[filter,opacity,transform] duration-300 group-hover:opacity-100 peer-checked:opacity-100 peer-checked:grayscale-0 motion-safe:group-hover:-translate-y-0.5 motion-safe:peer-checked:scale-105"
              >
                {isTerrain(message) ? <Terrain type={message} className="block h-12 w-full" /> : isPicture(message) && <PixelArt name={message} className="size-9" />}
              </span>
              <span className={cn("min-w-0", isTerrain(message) && "px-3 py-2")}>
                <span className="block truncate text-sm font-medium">{written ? t(`options.${message}`) : option}</span>
                {hint && <span className="block text-xs leading-snug text-muted-foreground">{hint}</span>}
              </span>
            </label>
          );
        })}
      </div>
    </fieldset>
  );
}
