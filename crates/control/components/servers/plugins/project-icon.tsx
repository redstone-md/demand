import { cn } from "@/lib/utils";

interface ProjectIconProps {
  title: string;
  iconUrl?: string | null;
  /** Modrinth's accent colour of the project, as an RGB integer. */
  color?: number | null;
  className?: string;
}

/** A project's icon, or its initial on its accent colour when it has none. */
export function ProjectIcon({ title, iconUrl, color, className }: ProjectIconProps) {
  const base = cn("size-10 shrink-0 rounded-lg border bg-muted object-cover", className);
  if (iconUrl) {
    return <img src={iconUrl} alt="" loading="lazy" className={base} />;
  }
  const hue = color ?? hashColor(title);
  // Dark text on light accents, white on dark ones (WCAG luminance, 0.18 is the equal-contrast point).
  const channel = (shift: number) => {
    const c = ((hue >> shift) & 0xff) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const light = 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) > 0.18;
  const style = { backgroundColor: `#${hue.toString(16).padStart(6, "0")}`, color: light ? "#111111" : "#ffffff" };
  return (
    <span aria-hidden="true" style={style} className={cn(base, "grid place-items-center font-semibold")}>
      {title.trim().charAt(0).toUpperCase() || "?"}
    </span>
  );
}

/** A stable muted colour from a name. */
function hashColor(name: string): number {
  let hash = 0;
  for (const char of name) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
  const channel = (shift: number) => 64 + ((hash >> shift) & 0x7f);
  return (channel(0) << 16) | (channel(8) << 8) | channel(16);
}
