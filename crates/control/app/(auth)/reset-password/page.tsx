import { resetPassword, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Set a new password", robots: { index: false } };

export default function ResetPasswordPage({ data }: PageProps<"/reset-password">) {
  const t = useTranslations("auth");
  const { token } = data;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("reset.title")}</h1>
        <p className="text-sm text-muted-foreground">{t("reset.lead")}</p>
      </div>
      {token ? (
        <ActionForm
          action={resetPassword}
          hidden={{ token }}
          block
          fields={[{ name: "password", label: t("reset.password"), type: "password", autoComplete: "new-password" }]}
          submit={t("reset.submit")}
        />
      ) : (
        <p className="text-sm text-danger">
          {t("reset.noToken")}{" "}
          <Link href="/forgot-password" className="underline">
            {t("reset.askAgain")}
          </Link>
          .
        </p>
      )}
    </div>
  );
}
