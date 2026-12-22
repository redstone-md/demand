import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { NewLimitForm } from "@/components/room/limit-form";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "New limit" };

/** The form of a new limit. */
export default function NewLimitPage({ data }: PageProps<"/machines/limits/new">) {
  const t = useTranslations("room.form");
  return (
    <Page fill title={t("title")} description={t("lead")}>
      <OwnerSwitcher owners={data.owners} current={data.owner} path="/machines/limits/new" />
      <NewLimitForm key={data.owner} owner={data.owner} options={data.options} />
    </Page>
  );
}
