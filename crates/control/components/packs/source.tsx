import type { Loader, PackSource } from "@volt/api";
import { siCurseforge, siModrinth } from "simple-icons";

import { cn } from "@/lib/utils";

export const SOURCES: PackSource[] = ["modrinth", "curseforge"];
export const LOADERS: Loader[] = ["neoforge", "forge", "fabric", "quilt"];
/** Names of their own, the same in every language. */
export const SOURCE_NAMES: Record<PackSource, string> = { modrinth: "Modrinth", curseforge: "CurseForge" };

const GLYPHS = { modrinth: siModrinth, curseforge: siCurseforge };

/** The logo of a catalogue. */
export function SourceIcon({ source, className }: { source: PackSource; className?: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className={cn("size-4 shrink-0", className)}>
      <path d={GLYPHS[source].path} />
    </svg>
  );
}

/** Where a pack is on the way to a server. */
export const packHref = (source: PackSource, project: string, version?: string) =>
  `/servers/new/in/minecraft/packs/${source}/${encodeURIComponent(project)}${version ? `?version=${encodeURIComponent(version)}` : ""}`;
