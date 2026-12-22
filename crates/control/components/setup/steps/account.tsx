import { foundInstance, type ProviderInfo } from "@volt/api";
import { useTranslations } from "use-intl";

import { ServerError } from "@/components/app/server-error";
import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { useActionForm } from "@/components/forms/use-action-form";
import { Button } from "@/components/ui/button";

import { useDraft } from "../draft";
import { Frame } from "../frame";
import { Rail } from "../rail";
import { PlayerCard } from "../stage/cards";
import { TopBar } from "../top-bar";

/** The first account; it owns the instance. */
export function AccountStep({ providers, error, onBack }: { providers: ProviderInfo[]; error?: string; onBack: () => void }) {
  const t = useTranslations("setup.account");
  const all = useTranslations("setup");
  const { draft, keep, loaded } = useDraft("account", { name: "", email: "" });
  const form = useActionForm(foundInstance, ["name", "email", "password"]);
  return (
    <Frame
      id="account"
      title={t("title")}
      text={t("text")}
      header={
        <TopBar>
          <Rail step="account" reached={-1} />
        </TopBar>
      }
      scene={{ picture: "cherry", state: "online" }}
      stage={<PlayerCard name={draft.name} />}
      footer={
        <>
          <Button type="button" variant="ghost" size="lg" onClick={onBack}>
            {all("back")}
          </Button>
          <Button type="submit" form="setup-account" size="lg" pending={form.pending} className="ml-auto h-11 flex-1 @2xl/setup:flex-none @2xl/setup:px-8">
            {t("submit")}
          </Button>
        </>
      }
    >
      <ServerError message={error} />
      <div data-part="" className="grid gap-5">
        <OAuthButtons providers={providers} next="/setup" setup />
        <form
          id="setup-account"
          // The kept draft arrives after the first render; fields take their first value once.
          key={String(loaded)}
          action={form.formAction}
          className="grid gap-4"
          onInput={(event) => {
            const input = event.target as HTMLInputElement;
            if (input.name === "name" || input.name === "email") keep({ [input.name]: input.value });
          }}
        >
          {form.field({ name: "name", label: t("name"), hint: t("nameHint"), autoComplete: "name", defaultValue: draft.name })}
          {form.field({ name: "email", label: t("email"), type: "email", autoComplete: "email", defaultValue: draft.email })}
          {form.field({ name: "password", label: t("password"), hint: t("passwordHint"), type: "password", autoComplete: "new-password" })}
          {form.status}
        </form>
      </div>
    </Frame>
  );
}
