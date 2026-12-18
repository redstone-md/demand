import { verifyEmail, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Confirm your email", robots: { index: false } };

// The link only opens this page; confirming takes a click, so mail scanners that open links do not use it up.
export default function VerifyEmailPage({ data }: PageProps<"/verify-email">) {
  const t = useTranslations("auth");
  const { token } = data;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">{t("verify.title")}</h1>
        <p className="text-sm text-muted-foreground">{t("verify.lead")}</p>
      </div>
      <ActionForm action={verifyEmail} hidden={{ token }} fields={[]} submit={t("verify.submit")} block />
    </div>
  );
}
