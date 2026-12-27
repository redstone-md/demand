import { approveApp, declineApp, signOut, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ActionForm } from "@/components/forms/action-form";
import { ChoiceCards } from "@/components/forms/choice-cards";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

export const metadata = { title: "Connect an app", robots: { index: false } };

/** Where an AI app such as ChatGPT sends the person: they sign in, choose what it may do, and let it in or not. */
export default function AuthorizePage({ data }: PageProps<"/oauth/authorize">) {
  const t = useTranslations("connections");
  const serverText = useServerText();
  const { app, viewer } = data;
  if (!app || !viewer) {
    return (
      <div className="space-y-6">
        <div className="space-y-2">
          <h1 className="text-2xl font-semibold tracking-tight">{t("wrong.title")}</h1>
          <p className="text-sm text-muted-foreground">{serverText(data.problem ?? "")}</p>
        </div>
        <Button asChild variant="outline">
          <Link href="/dashboard">{t("wrong.home")}</Link>
        </Button>
      </div>
    );
  }
  const { state, scope, resource, ...required } = data.request;
  const request = { ...required, state: state ?? undefined, scope: scope ?? undefined, resource: resource ?? undefined };
  return (
    <div className="space-y-6">
      <div className="space-y-2">
        <h1 className="text-2xl font-semibold tracking-tight text-balance break-words">{t("ask.title", { name: app.name })}</h1>
        <p className="text-sm break-words text-muted-foreground">
          {app.local ? t("ask.destinationLocal") : t.rich("ask.destination", { host: app.host, site: (host) => <strong className="font-medium text-foreground">{host}</strong> })}
        </p>
      </div>
      <div className="space-y-2">
        <ActionForm action={approveApp} hidden={app.manage ? request : { ...request, access: "view" }} block submit={t("ask.allow")}>
          {app.manage ? (
            <fieldset className="@container space-y-2">
              <legend className="mb-2 text-sm font-medium">{t("ask.level")}</legend>
              <ChoiceCards
                id="access"
                name="access"
                defaultValue="view"
                options={[
                  { value: "view", label: t("view"), hint: t("ask.viewText") },
                  { value: "manage", label: t("manage"), hint: t("ask.manageText") },
                ]}
              />
            </fieldset>
          ) : (
            <p className="rounded-xl border bg-muted/30 p-4 text-sm">{t("ask.onlyView")}</p>
          )}
        </ActionForm>
        <ActionForm action={declineApp} hidden={request} block variant="outline" submit={t("ask.decline")} />
      </div>
      <p className="text-xs text-muted-foreground">{t("ask.later")}</p>
      <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-4">
        <p className="min-w-0 text-sm break-words text-muted-foreground">{t("ask.signedInAs", { email: viewer.email })}</p>
        <ActionForm action={signOut} hidden={{ next: data.here }} variant="outline" submit={t("ask.switchAccount")} />
      </div>
    </div>
  );
}
