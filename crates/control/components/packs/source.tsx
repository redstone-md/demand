import type { Loader, PackSource } from "@volt/api";
import { FileArchive } from "lucide-react";
import { siCurseforge, siModrinth } from "simple-icons";

import { cn } from "@/lib/utils";

/** Those with a catalogue; `file` is a pack somebody uploaded. */
export const SOURCES: Exclude<PackSource, "file">[] = ["modrinth", "curseforge"];
export const LOADERS: Loader[] = ["neoforge", "forge", "fabric", "quilt"];
/** Names of their own, the same in every language. */
export const SOURCE_NAMES: Record<PackSource, string> = { modrinth: "Modrinth", curseforge: "CurseForge", file: ".mrpack" };

const GLYPHS = { modrinth: siModrinth, curseforge: siCurseforge };

/** The logo of a catalogue, or a file. */
export function SourceIcon({ source, className }: { source: PackSource; className?: string }) {
  if (source === "file") return <FileArchive aria-hidden="true" className={cn("size-4 shrink-0", className)} />;
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className={cn("size-4 shrink-0", className)}>
      <path d={GLYPHS[source].path} />
    </svg>
  );
}

/** Where a pack is on the way to a server. */
export const packHref = (source: PackSource, project: string, version?: string) =>
  `/servers/new/in/minecraft/packs/${source}/${encodeURIComponent(project)}${version ? `?version=${encodeURIComponent(version)}` : ""}`;
