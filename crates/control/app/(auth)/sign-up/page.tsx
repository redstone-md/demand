import { signUp, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ServerError } from "@/components/app/server-error";
import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { ActionForm } from "@/components/forms/action-form";
import { withNext } from "@/lib/next";

export const metadata = { title: "Create an account" };

export default function SignUpPage({ data, searchParams }: PageProps<"/sign-up">) {
  const t = useTranslations("auth");
  const next = typeof searchParams.next === "string" ? searchParams.next : undefined;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("signUp.title")}</h1>
        <p className="text-sm text-muted-foreground">{t("signUp.lead")}</p>
      </div>
      <ServerError message={data.error ?? undefined} />
      {data.mayRegister ? (
        <>
          <OAuthButtons providers={data.providers} next={next} />
          <ActionForm
            action={signUp}
            hidden={{ next }}
            block
            fields={[
              { name: "name", label: t("name"), autoComplete: "name" },
              { name: "email", label: t("email"), type: "email", autoComplete: "email" },
              { name: "password", label: t("password"), type: "password", autoComplete: "new-password" },
            ]}
            submit={t("signUp.submit")}
          />
        </>
      ) : (
        <p role="status" className="rounded-md border p-3 text-sm text-muted-foreground">
          {t("signUp.inviteOnly")}
        </p>
      )}
      <p className="text-sm text-muted-foreground">
        {t("signUp.registered")}{" "}
        <Link href={withNext("/sign-in", next)} className="text-foreground underline underline-offset-4">
          {t("signUp.signIn")}
        </Link>
      </p>
    </div>
  );
}
