import { deleteLibrary, type PageProps } from "@volt/api";
import { ArrowLeft, Library, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { DeleteForm } from "@/components/forms/delete-form";
import { FormSection } from "@/components/forms/form-section";
import { LibrarySettingsForm, libraryGroups } from "@/components/libraries/library-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Library settings" };

/** A library's name, places, machine and servers, and its deletion. */
export default function LibrarySettingsPage({ data }: PageProps<"/libraries/[id]/settings">) {
  const t = useTranslations("libraries");
  const form = useTranslations("libraries.form");
  const { library } = data;
  const groups = libraryGroups(form, data.options, library);
  return (
    <Page
      fill
      title={t("form.settingsTitle", { library: library.name })}
      actions={
        <Button asChild variant="outline">
          <Link href={`/libraries/${library.id}`}>
            <ArrowLeft /> {t("back")}
          </Link>
        </Button>
      }
    >
      <SettingsPanes
        label={t("settings")}
        name={`library:${library.id}`}
        panes={[
          ...groups.map(({ id, title, icon }) => ({ id, label: title, icon: icon ?? Library })),
          { id: "danger", label: t("danger.title"), icon: TriangleAlert, danger: true },
        ]}
      >
        {(open, onOpen) => (
          <>
            <div hidden={open === "danger"} className="flex min-h-0 flex-1 flex-col [&[hidden]]:hidden">
              <LibrarySettingsForm library={library} options={data.options} only={open === "danger" ? groups[0].id : open} onGroup={onOpen} />
            </div>
            <Pane open={open === "danger"}>
              <FormSection stacked title={t("danger.title")} description={t("danger.text")} icon={TriangleAlert}>
                <DeleteForm
                  action={deleteLibrary}
                  id={library.id}
                  text={t("danger.delete", { name: library.name })}
                  title={t("danger.confirmTitle", { name: library.name })}
                  button={t("danger.action")}
                />
              </FormSection>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
