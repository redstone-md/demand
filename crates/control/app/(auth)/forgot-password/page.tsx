import { forgotPassword } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Reset your password" };

export default function ForgotPasswordPage() {
  const t = useTranslations("auth");
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("forgot.title")}</h1>
        <p className="text-sm text-muted-foreground">{t("forgot.lead")}</p>
      </div>
      <ActionForm
        action={forgotPassword}
        block
        fields={[{ name: "email", label: t("email"), type: "email", autoComplete: "email" }]}
        submit={t("forgot.submit")}
      />
      <Link href="/sign-in" className="block text-sm text-muted-foreground hover:text-foreground">
        {t("forgot.back")}
      </Link>
    </div>
  );
}
