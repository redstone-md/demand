import type { PageProps } from "@volt/api";
import { MailPlus, UsersRound, UserRoundPlus } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { PageHeader } from "@/components/app/page-header";
import { InviteForm } from "@/components/team/invite-form";
import { InviteRow } from "@/components/team/invite-row";
import { MemberRow } from "@/components/team/member-row";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "Team" };

/** Members of an account and its pending invites; `?owner=` shows a team the viewer manages for someone else. */
export default function TeamPage({ data }: PageProps<"/team">) {
  const t = useTranslations("team");
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} />
      <OwnerSwitcher owners={data.teams} current={data.owner.id} path="/team" />
      <div className="grid items-start gap-3.5 lg:grid-cols-5">
        <div className="grid gap-3.5 lg:col-span-3">
          <BentoTile title={t("members.title")} icon={UsersRound}>
            {data.members.length === 0 ? (
              <p className="text-sm text-muted-foreground">{t("members.empty")}</p>
            ) : (
              <ul className="divide-y">
                {data.members.map((member) => (
                  <MemberRow
                    key={member.grantId}
                    member={member}
                    servers={data.servers}
                    canGrantOwnership={data.canGrantOwnership}
                  />
                ))}
              </ul>
            )}
          </BentoTile>
          <BentoTile title={t("pending.title")} icon={MailPlus}>
            {data.invites.length === 0 ? (
              <p className="text-sm text-muted-foreground">{t("pending.empty")}</p>
            ) : (
              <ul className="divide-y">
                {data.invites.map((invite) => (
                  <InviteRow key={invite.id} invite={invite} />
                ))}
              </ul>
            )}
          </BentoTile>
        </div>
        <BentoTile title={t("invite.title")} icon={UserRoundPlus} tone="hero" className="lg:col-span-2">
          <p className="text-sm text-muted-foreground">{t("invite.text")}</p>
          <InviteForm
            key={data.owner.id}
            owner={data.owner.id}
            servers={data.servers}
            canGrantOwnership={data.canGrantOwnership}
          />
        </BentoTile>
      </div>
    </div>
  );
}
