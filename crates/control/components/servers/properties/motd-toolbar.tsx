import { useTranslations } from "use-intl";

import { fromInput, toInput } from "./draft";
import { MOTD_COLORS, MOTD_STYLES } from "./motd";
import type { ColorId } from "./schema";

interface MotdToolbarProps {
  /** The MOTD input, whose caret the codes go to. */
  inputId: string;
  value: string;
  onChange: (value: string) => void;
}

/** How each style button reads: the letter editors use for it, drawn in that style. */
const STYLE_LOOK: Record<(typeof MOTD_STYLES)[number], [string, string]> = {
  l: ["B", "font-bold"],
  o: ["I", "italic"],
  n: ["U", "underline"],
  m: ["S", "line-through"],
  k: ["?!", ""],
  r: ["↺", ""],
};

/** Buttons that insert `§` codes at the caret, since keyboards rarely have `§`. */
export function MotdToolbar({ inputId, value, onChange }: MotdToolbarProps) {
  const t = useTranslations("properties.motd");
  const insert = (code: string) => {
    const input = document.getElementById(inputId) as HTMLInputElement | null;
    const shown = toInput(value);
    const start = input?.selectionStart ?? shown.length;
    const end = input?.selectionEnd ?? shown.length;
    onChange(fromInput(`${shown.slice(0, start)}§${code}${shown.slice(end)}`));
    requestAnimationFrame(() => {
      input?.focus();
      input?.setSelectionRange(start + 2, start + 2);
    });
  };
  return (
    <div role="toolbar" aria-label={t("toolbar")} className="flex flex-wrap items-center gap-1">
      {(Object.entries(MOTD_COLORS) as [ColorId, string][]).map(([code, color]) => (
        <button
          key={code}
          type="button"
          onClick={() => insert(code)}
          title={`§${code} ${t(`colors.${code}`)}`}
          aria-label={t("insert", { name: t(`colors.${code}`) })}
          className="size-6 rounded-sm border border-border outline-none hover:ring-2 hover:ring-ring/60 focus-visible:ring-[3px] focus-visible:ring-ring/50"
          style={{ backgroundColor: color }}
        />
      ))}
      <span className="mx-1 h-5 w-px bg-border" aria-hidden="true" />
      {MOTD_STYLES.map((code) => (
        <button
          key={code}
          type="button"
          onClick={() => insert(code)}
          title={`§${code} ${t(`styles.${code}`)}`}
          aria-label={t("insert", { name: t(`styles.${code}`) })}
          className={`grid h-6 min-w-6 place-items-center rounded-sm border px-1.5 font-mono text-xs outline-none hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 ${STYLE_LOOK[code][1]}`}
        >
          {STYLE_LOOK[code][0]}
        </button>
      ))}
    </div>
  );
}
