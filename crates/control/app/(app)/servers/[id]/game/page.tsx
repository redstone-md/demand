import type { PageProps } from "@volt/api";
import { Gamepad2 } from "lucide-react";
import { useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { LockedVariables } from "@/components/servers/locked-variables";
import { GameSettingsForm } from "@/components/servers/server-form";
import { ServerShell } from "@/components/servers/server-shell";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Game settings" };

/** The egg variables of a server: what the owner can change, and what the game fixes. */
export default function ServerGamePage({ data }: PageProps<"/servers/[id]/game">) {
  const t = useTranslations("servers");
  const { server, egg } = data;
  const editable = egg?.variables.some((variable) => variable.editable) ?? false;
  return (
    <ServerShell server={server} egg={egg} tab="game">
      <div className="rounded-2xl border bg-card p-5 @xl:p-6">
        {!egg ? (
          <TileEmpty>{t("detail.eggGone")}</TileEmpty>
        ) : editable ? (
          <GameSettingsForm egg={egg} server={server} />
        ) : (
          <>
            <Empty className="mb-6 border border-dashed">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Gamepad2 />
                </EmptyMedia>
                <EmptyTitle>{t("sections.game.emptyTitle")}</EmptyTitle>
                <EmptyDescription>{t("sections.game.emptyText")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
            <LockedVariables variables={egg.variables} />
          </>
        )}
      </div>
    </ServerShell>
  );
}
