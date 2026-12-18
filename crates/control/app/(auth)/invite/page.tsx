import { acceptInvite, registerWithInvite, signOut, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { ActionForm } from "@/components/forms/action-form";
import { RightsSummary } from "@/components/team/rights-summary";
import { withNext } from "@/lib/next";

export const metadata = { title: "Invite" };

/** Where an invite link lands: sign up with the invited address, sign in to an existing account, or accept while
 * signed in. */
export default function InvitePage({ data }: PageProps<"/invite">) {
  const t = useTranslations("team.page");
  const presets = useTranslations("team.presets");
  const invite = data.invite;
  if (!invite) {
    return (
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("invalidTitle")}</h1>
        <p className="text-sm text-muted-foreground">{t("invalidText")}</p>
      </div>
    );
  }
  const here = `/invite?token=${encodeURIComponent(data.token)}`;
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-2xl font-semibold tracking-tight">{t("title", { owner: invite.ownerName })}</h1>
        <p className="text-sm text-muted-foreground">
          {t("text", { preset: presets(`${invite.rights.preset}.name`) })}
        </p>
        <RightsSummary rights={invite.rights} />
      </div>
      {data.viewer ? (
        <div className="space-y-4">
          <p className="text-sm">{t("signedInAs", { email: data.viewer.email })}</p>
          {invite.wrongAccount ? (
            <>
              <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm">
                {t("wrongAccount", { email: invite.email })}
              </p>
              <ActionForm action={signOut} hidden={{ next: here }} block submit={t("switchAccount")} />
            </>
          ) : (
            <ActionForm action={acceptInvite} hidden={{ token: data.token }} block submit={t("accept")} />
          )}
        </div>
      ) : data.accountExists ? (
        <div className="space-y-4">
          <p className="text-sm">{t("existing", { email: invite.email })}</p>
          <OAuthButtons providers={data.providers} next={here} />
          <Link
            href={withNext("/sign-in", here)}
            className="inline-flex text-sm text-foreground underline underline-offset-4"
          >
            {t("signIn")}
          </Link>
        </div>
      ) : (
        <div className="space-y-4">
          <h2 className="font-semibold">{t("signUp")}</h2>
          <OAuthButtons providers={data.providers} next="/servers" invite={data.token} />
          <ActionForm
            action={registerWithInvite}
            hidden={{ token: data.token }}
            block
            fields={[
              {
                name: "invitedEmail",
                label: t("email"),
                type: "email",
                defaultValue: invite.email,
                disabled: true,
              },
              { name: "name", label: t("name"), autoComplete: "name" },
              {
                name: "password",
                label: t("password"),
                type: "password",
                autoComplete: "new-password",
              },
            ]}
            submit={t("create")}
          />
        </div>
      )}
    </div>
  );
}
