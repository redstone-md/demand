import type { ServerLink } from "@volt/api";
import { ChevronRight, PuzzleIcon } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

/** Shown for software without plugins or mods, with links to the viewer's servers that have them. */
export function UnsupportedServer({ alternatives }: { alternatives: ServerLink[] }) {
  const t = useTranslations("plugins.unsupported");
  return (
    <Empty className="rounded-2xl border bg-card py-12">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <PuzzleIcon />
        </EmptyMedia>
        <EmptyTitle>{t("title")}</EmptyTitle>
        <EmptyDescription>{t("text")}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent className="w-full max-w-md">
        <p className="text-sm font-medium">{t("others")}</p>
        {alternatives.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("none")}</p>
        ) : (
          <ul className="flex w-full flex-col divide-y rounded-lg border text-left">
            {alternatives.map((server) => (
              <li key={server.id}>
                <Link
                  href={`/servers/${server.id}/plugins`}
                  className="flex items-center justify-between gap-3 px-3 py-2 text-sm hover:bg-accent/40 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
                >
                  <span className="truncate font-medium">{server.name}</span>
                  <span className="flex items-center gap-1 text-muted-foreground">
                    {server.software} <ChevronRight className="size-4" aria-hidden="true" />
                  </span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </EmptyContent>
    </Empty>
  );
}
