import { createCloudMachine, type PageProps } from "@volt/api";
import { ArrowLeft, Cloud, Globe, Moon, Sun } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { StepList } from "@/components/app/step-list";
import { ActionForm } from "@/components/forms/action-form";
import { formatBytes } from "@/components/machines/format";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Create a cloud machine" };

const MIB = 1024 * 1024;

/** Creates a VM in a connected cloud account; the VM enrols itself as a machine on first boot. */
export default function NewCloudMachinePage({ data }: PageProps<"/machines/new/cloud">) {
  const t = useTranslations("clouds.create");
  const providers = useTranslations("clouds.provider");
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
      <div className="flex w-full max-w-6xl flex-col gap-6">
        <PageHeader title={t("title")} description={t("lead")} actions={back} />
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
      </div>
    );
  }
  const { disk } = data;
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} actions={back} />
      <div className="grid items-start gap-3.5 lg:grid-cols-5">
        <section className="rounded-2xl border bg-card p-5 sm:p-6 lg:col-span-3">
          <ActionForm
            action={createCloudMachine}
            submit={t("submit")}
            fields={[
              {
                name: "account",
                label: t("account"),
                options: data.accounts.map((account) => ({
                  value: account.id,
                  label: `${account.name} · ${providers(account.provider)} · ${account.region}`,
                })),
              },
              { name: "name", label: t("name"), hint: t("nameHint") },
              {
                name: "machineType",
                label: t("type"),
                hint: t("typeHint"),
                options: data.offers.map((offer) => ({
                  value: offer.name,
                  label: t("offer", { name: offer.name, cpus: offer.cpus, memory: formatBytes(offer.memoryMb * MIB), arch: offer.arch }),
                })),
              },
              {
                name: "diskGb",
                label: t("disk"),
                hint: t("diskHint", { min: disk.min, max: disk.max }),
                type: "number",
                min: disk.min,
                max: disk.max,
                defaultValue: String(disk.default),
              },
            ]}
          />
        </section>
        <StepList steps={notes} numbered={false} className="lg:col-span-2" />
      </div>
    </div>
  );
}
