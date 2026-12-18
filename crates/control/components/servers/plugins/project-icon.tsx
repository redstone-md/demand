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
  const style = { backgroundColor: `#${hue.toString(16).padStart(6, "0")}` };
  return (
    <span aria-hidden="true" style={style} className={cn(base, "grid place-items-center font-semibold text-white")}>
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
