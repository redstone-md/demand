import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { LibraryForm } from "@/components/libraries/library-form";
import { OwnerSwitcher } from "@/components/team/owners";

export const metadata = { title: "New library" };

/** The form of a new library. */
export default function NewLibraryPage({ data }: PageProps<"/libraries/new">) {
  const t = useTranslations("libraries.form");
  return (
    <Page title={t("title")} description={t("lead")}>
      <OwnerSwitcher owners={data.owners} current={data.owner} path="/libraries/new" />
      <div className="rounded-2xl border bg-card p-5 @xl:p-6">
        <LibraryForm key={data.owner} owner={data.owner} options={data.options} />
      </div>
    </Page>
  );
}
