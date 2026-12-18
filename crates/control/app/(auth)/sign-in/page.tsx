import { signIn, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ServerError } from "@/components/app/server-error";
import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { ActionForm } from "@/components/forms/action-form";
import { withNext } from "@/lib/next";

export const metadata = { title: "Sign in" };

export default function SignInPage({ data, searchParams }: PageProps<"/sign-in">) {
  const t = useTranslations("auth");
  const next = typeof searchParams.next === "string" ? searchParams.next : undefined;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("signIn.title")}</h1>
        <p className="text-sm text-muted-foreground">{t("signIn.lead")}</p>
      </div>
      <ServerError message={data.error ?? undefined} />
      <OAuthButtons providers={data.providers} next={next} />
      <ActionForm
        action={signIn}
        hidden={{ next }}
        block
        fields={[
          { name: "email", label: t("email"), type: "email", autoComplete: "email" },
          { name: "password", label: t("password"), type: "password", autoComplete: "current-password" },
        ]}
        submit={t("signIn.submit")}
      >
        <Link href="/forgot-password" className="-mt-2 justify-self-end text-xs text-muted-foreground hover:text-foreground">
          {t("signIn.forgot")}
        </Link>
      </ActionForm>
      <p className="text-sm text-muted-foreground">
        {t("signIn.noAccount")}{" "}
        <Link href={withNext("/sign-up", next)} className="text-foreground underline underline-offset-4">
          {t("signIn.create")}
        </Link>
      </p>
    </div>
  );
}
