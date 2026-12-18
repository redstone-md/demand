import { addCloudAccount, type PageProps } from "@volt/api";
import { ArrowLeft, KeyRound, ShieldCheck, UserPlus } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { StepList } from "@/components/app/step-list";
import { ActionForm } from "@/components/forms/action-form";
import { useOwnerFields } from "@/components/team/owners";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Connect a cloud account" };

/** Connects an AWS account by an access key, with the steps to create one. */
export default function AddCloudAccountPage({ data }: PageProps<"/clouds/new">) {
  const t = useTranslations("clouds.add");
  const owner = useOwnerFields(data.owners);
  const steps = [
    { id: "user", icon: UserPlus, title: t("steps.user.title"), text: t("steps.user.text") },
    { id: "policy", icon: ShieldCheck, title: t("steps.policy.title"), text: t("steps.policy.text") },
    { id: "key", icon: KeyRound, title: t("steps.key.title"), text: t("steps.key.text") },
  ];
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader
        title={t("title")}
        description={t("lead")}
        actions={
          <Button asChild variant="outline">
            <Link href="/clouds">
              <ArrowLeft /> {t("back")}
            </Link>
          </Button>
        }
      />
      <div className="grid items-start gap-3.5 lg:grid-cols-5">
        <section className="rounded-2xl border bg-card p-5 sm:p-6 lg:col-span-3">
          <ActionForm
            action={addCloudAccount}
            submit={t("submit")}
            hidden={{ provider: "aws" }}
            fields={[
              ...owner,
              { name: "name", label: t("name"), hint: t("nameHint") },
              {
                name: "region",
                label: t("region"),
                hint: t("regionHint"),
                options: data.regions.map((region) => ({ value: region, label: region })),
              },
              { name: "keyId", label: t("keyId"), autoComplete: "off" },
              { name: "secret", label: t("secret"), type: "password", autoComplete: "off" },
            ]}
          />
        </section>
        <StepList title={t("guideTitle")} steps={steps} className="lg:col-span-2" />
      </div>
    </div>
  );
}
