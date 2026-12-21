import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { NewLibraryForm } from "@/components/libraries/library-form";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "New library" };

/** The form of a new library. */
export default function NewLibraryPage({ data }: PageProps<"/libraries/new">) {
  const t = useTranslations("libraries.form");
  return (
    <Page fill title={t("title")} description={t("lead")}>
      <OwnerSwitcher owners={data.owners} current={data.owner} path="/libraries/new" />
      <NewLibraryForm key={data.owner} owner={data.owner} options={data.options} />
    </Page>
  );
}
