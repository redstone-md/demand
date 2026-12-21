import { deleteEgg, editEgg, type PageProps } from "@volt/api";
import { ArrowLeft, FileCode, Trash2, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { BannerHeader } from "@/components/games/banner-header";
import { OriginBadge } from "@/components/games/origin-badge";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Edit game" };

/** The source editor of an egg that is not built in, and its removal. */
export default function EditGamePage({ data }: PageProps<"/games/[id]/edit">) {
  const t = useTranslations("games.edit");
  const { egg } = data;
  return (
    <Page>
      <BannerHeader
        game={{ name: egg.name, seed: egg.id }}
        title={t("title", { name: egg.name })}
        subtitle={t("lead")}
        badges={<OriginBadge origin={egg.origin} />}
        size="sm"
        actions={
          <Button asChild variant="outline">
            <Link href={`/games/${egg.id}`}>
              <ArrowLeft /> {t("back")}
            </Link>
          </Button>
        }
      />
      <div className="rounded-2xl border bg-card p-5 @xl:p-6">
        <ActionForm
          action={editEgg}
          hidden={{ id: egg.id }}
          submit={t("save")}
          groups={[
            {
              id: "source",
              title: t("sourceTitle"),
              description: t("sourceText"),
              icon: FileCode,
              fields: [{ name: "source", label: t("source"), type: "textarea", rows: 28, defaultValue: data.source }],
            },
          ]}
        />
      </div>
      <div className="rounded-2xl border border-destructive/40 bg-card p-5 @xl:p-6">
        <FormSection title={t("dangerTitle")} description={t("dangerText")} icon={TriangleAlert}>
          <Form action={deleteEgg} className="flex flex-wrap items-center justify-between gap-4">
            <input type="hidden" name="id" value={egg.id} />
            <p className="max-w-md text-sm text-muted-foreground">{t("deleteText", { name: egg.name })}</p>
            <Button type="submit" variant="outline" className="text-danger hover:bg-destructive/15 hover:text-foreground">
              <Trash2 /> {t("delete")}
            </Button>
          </Form>
        </FormSection>
      </div>
    </Page>
  );
}
