import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Stepper } from "@/components/forms/stepper";
import { EditionPicker } from "@/components/games/edition-picker";
import { GameIcon } from "@/components/games/game-art";
import { OriginBadge } from "@/components/games/origin-badge";
import { PackTeaser } from "@/components/packs/pack-teaser";
import { useNewServerMarks } from "@/components/servers/use-new-server-marks";

export const metadata = { title: "New server" };

/** Step two of a new server for a game with several server programs: which of them. */
export default function NewServerEditionPage({ data }: PageProps<"/servers/new/in/[game]">) {
  const t = useTranslations("games.editions");
  const steps = useTranslations("common.steps");
  const { game } = data;
  const marks = useNewServerMarks(game.id);
  return (
    <Page fill>
      <section data-reveal className="@container flex min-h-0 flex-1 flex-col rounded-2xl border bg-card">
        <div className="border-b px-5 py-4 @4xl:px-8">
          <Stepper label={steps("label")} steps={marks} current={marks.findIndex((mark) => mark.id === "edition")} />
        </div>
        <div className="min-h-0 flex-1 tall:overflow-y-auto">
          <div className="grid content-center gap-8 px-5 py-7 tall:min-h-full @4xl:px-8">
            <header className="flex items-center gap-4">
              <GameIcon name={game.name} seed={game.id} art={game.art} className="size-14 rounded-2xl" />
              <div className="min-w-0">
                <h1 className="text-2xl font-semibold tracking-tight">{t("pickTitle", { name: game.name })}</h1>
                <p className="text-sm leading-relaxed text-muted-foreground">{t("pickLead")}</p>
              </div>
            </header>
            {game.id === "minecraft" && <PackTeaser game={game.id} />}
            <EditionPicker
              game={game}
              href={(edition) => `/servers/new/${encodeURIComponent(edition.egg.id)}`}
              badge={({ egg }) => (egg.origin === "builtin" ? null : <OriginBadge origin={egg.origin} />)}
            />
          </div>
        </div>
      </section>
    </Page>
  );
}
