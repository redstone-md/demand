import { deleteLibrary, type PageProps } from "@volt/api";
import { ArrowLeft, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { DeleteForm } from "@/components/forms/delete-form";
import { FormSection } from "@/components/forms/form-section";
import { LibraryForm } from "@/components/libraries/library-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Library settings" };

/** A library's name, places, machine and servers, and its deletion. */
export default function LibrarySettingsPage({ data }: PageProps<"/libraries/[id]/settings">) {
  const t = useTranslations("libraries");
  const { library } = data;
  return (
    <Page
      title={t("form.settingsTitle", { library: library.name })}
      actions={
        <Button asChild variant="outline">
          <Link href={`/libraries/${library.id}`}>
            <ArrowLeft /> {t("back")}
          </Link>
        </Button>
      }
    >
      <div className="rounded-2xl border bg-card p-5 @xl:p-6">
        <LibraryForm library={library} options={data.options} />
      </div>
      <div className="rounded-2xl border border-destructive/40 bg-card p-5 @xl:p-6">
        <FormSection title={t("danger.title")} description={t("danger.text")} icon={TriangleAlert}>
          <DeleteForm
            action={deleteLibrary}
            id={library.id}
            text={t("danger.delete", { name: library.name })}
            title={t("danger.confirmTitle", { name: library.name })}
            button={t("danger.action")}
          />
        </FormSection>
      </div>
    </Page>
  );
}
