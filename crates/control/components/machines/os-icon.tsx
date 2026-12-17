import { Monitor, Server } from "lucide-react";
import {
  type SimpleIcon,
  siAlmalinux,
  siAlpinelinux,
  siApple,
  siArchlinux,
  siCentos,
  siDebian,
  siFedora,
  siFreebsd,
  siGentoo,
  siKalilinux,
  siLinux,
  siLinuxmint,
  siManjaro,
  siNixos,
  siOpensuse,
  siPopos,
  siProxmox,
  siRaspberrypi,
  siRedhat,
  siRockylinux,
  siTruenas,
  siUbuntu,
  siUnraid,
} from "simple-icons";

import { cn } from "@/lib/utils";

/** os-release ids (and sysinfo's names for other systems) to their logos. */
const LOGOS: Record<string, SimpleIcon> = {
  almalinux: siAlmalinux,
  alpine: siAlpinelinux,
  arch: siArchlinux,
  centos: siCentos,
  debian: siDebian,
  fedora: siFedora,
  freebsd: siFreebsd,
  gentoo: siGentoo,
  kali: siKalilinux,
  linuxmint: siLinuxmint,
  macos: siApple,
  manjaro: siManjaro,
  nixos: siNixos,
  "opensuse-leap": siOpensuse,
  "opensuse-tumbleweed": siOpensuse,
  pop: siPopos,
  proxmox: siProxmox,
  raspbian: siRaspberrypi,
  rhel: siRedhat,
  rocky: siRockylinux,
  truenas: siTruenas,
  ubuntu: siUbuntu,
  unraid: siUnraid,
};

/** Brand colours too dark for the dark theme fall back to the text colour. */
function readable(hex: string): string | undefined {
  const [r, g, b] = [0, 2, 4].map((at) => Number.parseInt(hex.slice(at, at + 2), 16) / 255);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.25 ? undefined : `#${hex}`;
}

interface OsIconProps {
  distribution: string;
  /** The long name, used when the id is unknown. */
  os: string;
  size?: "sm" | "lg";
  className?: string;
}

/** The operating system's logo in a rounded tile; Tux for other Linux systems, a generic icon otherwise. */
export function OsIcon({ distribution, os, size = "sm", className }: OsIconProps) {
  const logo = LOGOS[distribution.toLowerCase()] ?? (/linux/i.test(os) ? siLinux : undefined);
  const glyph = size === "lg" ? "size-7" : "size-5";
  return (
    <span
      className={cn(
        "flex shrink-0 items-center justify-center rounded-xl border bg-muted/40",
        size === "lg" ? "size-14 rounded-2xl" : "size-10",
        className,
      )}
      title={os || undefined}
      aria-hidden="true"
    >
      {logo ? (
        <svg viewBox="0 0 24 24" className={glyph} fill={readable(logo.hex) ?? "currentColor"}>
          <path d={logo.path} />
        </svg>
      ) : distribution === "windows" ? (
        <Monitor className={cn(glyph, "text-muted-foreground")} />
      ) : (
        <Server className={cn(glyph, "text-muted-foreground")} />
      )}
    </span>
  );
}
