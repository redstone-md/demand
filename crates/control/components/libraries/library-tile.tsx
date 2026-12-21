import type { LibraryPanel, ServerView } from "@volt/api";
import { Library } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { PlacesBar } from "@/components/libraries/places-bar";
import { StartHintLine } from "@/components/libraries/start-hint-line";
import { useStartHint } from "@/components/libraries/use-start-hint";
import { isTransitional, runLabel } from "@/components/servers/run-badge";

/** The library of a server on its overview: the places it shares, and what a start would do now. */
export function LibraryTile({ server, library }: { server: ServerView; library: LibraryPanel }) {
  const t = useTranslations("libraries.tile");
  const label = runLabel(server);
  const hint = useStartHint()(server.name, library.start, library.swap, label === "online" || isTransitional(label));
  return (
    <BentoTile
      title={t("title")}
      icon={Library}
      action={{ href: `/libraries/${library.id}`, label: t("open") }}
      className="@4xl:col-span-3"
    >
      <TileEmpty>{t("text", { library: library.name })}</TileEmpty>
      <PlacesBar running={library.running} max={library.maxRunning} />
      {hint && <StartHintLine hint={hint} />}
    </BentoTile>
  );
}
