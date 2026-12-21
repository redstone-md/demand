import type { PageProps } from "@volt/api";
import { ArrowLeft, Cloud, Globe, Moon, Sun } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { StepList } from "@/components/app/step-list";
import { CloudMachineForm } from "@/components/clouds/cloud-machine-form";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Create a cloud machine" };

/** Creates a VM in a connected cloud account; the VM enrols itself as a machine on first boot. */
export default function NewCloudMachinePage({ data }: PageProps<"/machines/new/cloud">) {
  const t = useTranslations("clouds.create");
  const notes = [
    { id: "sleep", icon: Moon, title: t("sleepTitle"), text: t("sleepText") },
    { id: "wake", icon: Sun, title: t("wakeTitle"), text: t("wakeText") },
    { id: "reach", icon: Globe, title: t("reachTitle"), text: t("reachText") },
  ];
  const back = (
    <Button asChild variant="outline">
      <Link href="/machines">
        <ArrowLeft /> {t("back")}
      </Link>
    </Button>
  );
  if (data.accounts.length === 0) {
    return (
      <Page title={t("title")} description={t("lead")} actions={back}>
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Cloud />
            </EmptyMedia>
            <EmptyTitle>{t("noAccountsTitle")}</EmptyTitle>
            <EmptyDescription>{t("noAccountsText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button asChild>
              <Link href="/clouds/new">{t("noAccountsTitle")}</Link>
            </Button>
          </EmptyContent>
        </Empty>
      </Page>
    );
  }
  return (
    <Page title={t("title")} description={t("lead")} actions={back}>
      <div className="grid items-start gap-3.5 @4xl:grid-cols-5">
        <section className="rounded-2xl border bg-card p-5 @xl:p-6 @4xl:col-span-3">
          <CloudMachineForm accounts={data.accounts} />
        </section>
        <StepList steps={notes} numbered={false} className="@4xl:col-span-2" />
      </div>
    </Page>
  );
}
