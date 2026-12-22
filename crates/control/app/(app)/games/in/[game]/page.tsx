import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { BannerHeader } from "@/components/games/banner-header";
import { DeleteEgg } from "@/components/games/delete-egg";
import { EditionPicker } from "@/components/games/edition-picker";
import { OriginBadge } from "@/components/games/origin-badge";
import { PackTeaser } from "@/components/packs/pack-teaser";

export const metadata = { title: "Game" };

/** A game that runs on several server programs, with each of them. */
export default function GameFamilyPage({ data }: PageProps<"/games/in/[game]">) {
  const t = useTranslations("games.editions");
  const { game, canManage } = data;
  return (
    <Page>
      <BannerHeader
        game={{ name: game.name, seed: game.id, art: game.art }}
        title={game.name}
        subtitle={`${t("count", { count: game.editions.length })} · ${t("lead")}`}
      />
      {game.id === "minecraft" && <PackTeaser game={game.id} />}
      <EditionPicker
        game={game}
        href={(edition) => `/games/${edition.egg.id}`}
        badge={({ egg }) => (egg.origin === "builtin" ? null : <OriginBadge origin={egg.origin} />)}
        corner={({ egg }) => (canManage && egg.origin !== "builtin" ? <DeleteEgg egg={egg} /> : undefined)}
      />
    </Page>
  );
}
