import type { LauncherView } from "@volt/api";
import { Plus, Users } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { InviteDialog } from "@/components/servers/launcher/people/invite-dialog";
import { InviteRow } from "@/components/servers/launcher/people/invite-row";
import { PlayerRow } from "@/components/servers/launcher/people/player-row";
import { Button } from "@/components/ui/button";

interface PeopleCardProps {
  view: LauncherView;
  onChanged: () => Promise<void>;
}

/** Who may play through the launcher: open invites, then accounts. The list scrolls inside the card. */
export function PeopleCard({ view, onChanged }: PeopleCardProps) {
  const t = useTranslations("launcher.people");
  const [inviting, setInviting] = useState(false);
  const { people } = view;
  const empty = people && people.players.length === 0 && people.invites.length === 0;
  return (
    <section data-reveal className="flex min-h-0 min-w-0 flex-col rounded-2xl border bg-card">
      <header className="flex shrink-0 items-start justify-between gap-3 p-5 pb-4 @xl:p-6 @xl:pb-4">
        <div className="grid gap-1">
          <h2 className="font-semibold">{t("title")}</h2>
          <p className="text-sm text-muted-foreground">{t(people ? "text" : "hidden")}</p>
        </div>
        {people && (
          <Button size="sm" className="shrink-0" onClick={() => setInviting(true)}>
            <Plus /> {t("invite")}
          </Button>
        )}
      </header>
      {empty && (
        <div className="grid flex-1 place-content-center justify-items-center gap-2 border-t p-8 text-center">
          <Users className="size-8 text-muted-foreground" aria-hidden="true" />
          <p className="font-medium">{t("none")}</p>
          <p className="max-w-xs text-sm text-balance text-muted-foreground">{t("noneText")}</p>
        </div>
      )}
      {people && !empty && (
        <div className="min-h-0 flex-1 border-t tall:overflow-y-auto tall:overscroll-contain">
          {people.invites.length > 0 && (
            <Group title={t("codes")}>
              {people.invites.map((invite) => (
                <InviteRow key={invite.id} invite={invite} address={view.address} onChanged={onChanged} />
              ))}
            </Group>
          )}
          {people.players.length > 0 && (
            <Group title={t("accounts")}>
              {people.players.map((player) => (
                <PlayerRow key={player.id} player={player} onChanged={onChanged} />
              ))}
            </Group>
          )}
        </div>
      )}
      <InviteDialog address={view.address} open={inviting} onClose={() => setInviting(false)} onMade={onChanged} />
    </section>
  );
}

function Group({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div>
      <h3 className="sticky top-0 z-[1] bg-card/95 px-5 pt-3 pb-1.5 text-xs font-medium text-muted-foreground backdrop-blur @xl:px-6">{title}</h3>
      <ul className="grid pb-2">{children}</ul>
    </div>
  );
}
