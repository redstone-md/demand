import { deleteLimit, type PageProps } from "@volt/api";
import { ArrowLeft, Gauge, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { DeleteForm } from "@/components/forms/delete-form";
import { FormSection } from "@/components/forms/form-section";
import { LimitSettingsForm, limitGroups } from "@/components/room/limit-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Limit settings" };

/** A limit's name, places and servers, and its deletion. */
export default function LimitPage({ data }: PageProps<"/machines/limits/[id]">) {
  const t = useTranslations("room");
  const form = useTranslations("room.form");
  const { limit } = data;
  const groups = limitGroups(form, data.options, limit);
  return (
    <Page
      fill
      title={t("form.settingsTitle", { limit: limit.name })}
      actions={
        <Button asChild variant="outline">
          <Link href="/machines/limits">
            <ArrowLeft /> {t("limits.back")}
          </Link>
        </Button>
      }
    >
      <SettingsPanes
        label={limit.name}
        name={`limit:${limit.id}`}
        panes={[
          ...groups.map(({ id, title, icon }) => ({ id, label: title, icon: icon ?? Gauge })),
          { id: "danger", label: t("danger.title"), icon: TriangleAlert, danger: true },
        ]}
      >
        {(open, onOpen) => (
          <>
            <div hidden={open === "danger"} className="flex min-h-0 flex-1 flex-col [&[hidden]]:hidden">
              <LimitSettingsForm limit={limit} options={data.options} only={open === "danger" ? groups[0].id : open} onGroup={onOpen} />
            </div>
            <Pane open={open === "danger"}>
              <FormSection stacked title={t("danger.title")} description={t("danger.text")} icon={TriangleAlert}>
                <DeleteForm
                  action={deleteLimit}
                  id={limit.id}
                  text={t("danger.delete", { name: limit.name })}
                  title={t("danger.confirmTitle", { name: limit.name })}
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
