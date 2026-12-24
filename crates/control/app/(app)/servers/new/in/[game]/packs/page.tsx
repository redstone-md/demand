import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Stepper } from "@/components/forms/stepper";
import { PackCatalogue } from "@/components/packs/pack-catalogue";
import { UploadPackDialog } from "@/components/packs/upload-pack-dialog";
import { usePackMarks } from "@/components/packs/use-pack-marks";

export const metadata = { title: "Modpacks" };

/** The modpacks a new server can be made from. */
export default function PackCataloguePage({ data }: PageProps<"/servers/new/in/[game]/packs">) {
  const t = useTranslations("packs");
  const steps = useTranslations("common.steps");
  const marks = usePackMarks(data.game.id);
  return (
    <Page fill>
      <section data-reveal className="@container flex min-h-0 flex-1 flex-col rounded-2xl border bg-card">
        <header className="flex flex-wrap items-center justify-between gap-x-8 gap-y-4 border-b px-4 py-4 @4xl:px-6">
          <div className="min-w-0">
            <h1 className="text-xl font-semibold tracking-tight">{t("title")}</h1>
            <p className="text-sm text-muted-foreground">{t("lead")}</p>
          </div>
          <UploadPackDialog />
          <div className="@container min-w-0 basis-full @4xl:order-none @4xl:ml-auto @4xl:max-w-md @4xl:flex-1">
            <Stepper label={steps("label")} steps={marks} current={1} />
          </div>
        </header>
        <PackCatalogue shelf={data.shelf} />
      </section>
    </Page>
  );
}
