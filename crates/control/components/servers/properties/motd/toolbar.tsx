import { AlignCenter, AlignLeft, AlignRight, Bold, Code, Dices, Italic, RemoveFormatting, Strikethrough, Underline, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

import { FLAGS, MOTD_COLORS, type Align, type ColorCode, type Flag, type Style } from "./motd";

const FLAG_ICONS: Record<Flag, LucideIcon> = { bold: Bold, italic: Italic, underline: Underline, strike: Strikethrough, obfuscated: Dices };
const ALIGN_ICONS: Record<Align, LucideIcon> = { left: AlignLeft, center: AlignCenter, right: AlignRight };

interface MotdToolbarProps {
  /** The style at the caret, which the pressed buttons show. */
  style: Style;
  align: Align;
  disabled: boolean;
  onColor: (color: ColorCode) => void;
  onFlag: (flag: Flag) => void;
  onClear: () => void;
  onAlign: (align: Align) => void;
  onCode: () => void;
}

/** Colours, formats and alignment for the line with the caret. Pressing a button leaves the selection alone. */
export function MotdToolbar({ style, align, disabled, onColor, onFlag, onClear, onAlign, onCode }: MotdToolbarProps) {
  const t = useTranslations("properties.motd");
  const button = (key: string, label: string, Icon: LucideIcon, pressed: boolean | undefined, act: () => void) => (
    <button
      key={key}
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={pressed}
      disabled={disabled}
      onClick={act}
      className="grid size-8 place-items-center rounded-lg text-muted-foreground transition-colors outline-none hover:bg-accent hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-pressed:bg-accent aria-pressed:text-link"
    >
      <Icon className="size-4" aria-hidden="true" />
    </button>
  );
  return (
    // Keeps the focus and the selection in the message while a button is pressed.
    <div role="toolbar" aria-label={t("toolbar")} onMouseDown={(event) => event.preventDefault()} className="flex flex-wrap items-center gap-x-3 gap-y-2">
      <div className="grid grid-cols-8 gap-1 max-md:w-full @3xl:grid-cols-16">
        {(Object.entries(MOTD_COLORS) as [ColorCode, string][]).map(([code, color]) => (
          <button
            key={code}
            type="button"
            title={t(`colors.${code}`)}
            aria-label={t(`colors.${code}`)}
            aria-pressed={style.color === code}
            disabled={disabled}
            onClick={() => onColor(code)}
            style={{ backgroundColor: color }}
            className={cn(
              "size-6 rounded-md ring-1 ring-white/15 transition-transform duration-150 outline-none ring-inset hover:scale-115 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring active:scale-95 motion-reduce:transition-none max-md:h-8 max-md:w-full max-md:hover:scale-100",
              "aria-pressed:outline-2 aria-pressed:outline-offset-2 aria-pressed:outline-foreground",
            )}
          />
        ))}
      </div>
      <div className="flex items-center gap-0.5 max-md:w-full max-md:justify-between max-md:gap-0">
        {(Object.keys(FLAGS) as Flag[]).map((flag) => button(flag, t(`styles.${flag}`), FLAG_ICONS[flag], style[flag], () => onFlag(flag)))}
        {button("clear", t("clear"), RemoveFormatting, undefined, onClear)}
        <span className="mx-1 h-5 w-px bg-border max-md:hidden" aria-hidden="true" />
        {(Object.keys(ALIGN_ICONS) as Align[]).map((side) => button(side, t(`align.${side}`), ALIGN_ICONS[side], align === side, () => onAlign(side)))}
        <span className="mx-1 h-5 w-px bg-border max-md:hidden" aria-hidden="true" />
        {button("code", t("showCode"), Code, undefined, onCode)}
      </div>
    </div>
  );
}
