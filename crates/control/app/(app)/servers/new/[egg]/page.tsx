import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { PageHeader } from "@/components/app/page-header";
import { ServerForm } from "@/components/servers/server-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "New server" };

/** Step two of a new server: its settings for the chosen game. */
export default function NewServerFormPage({ data }: PageProps<"/servers/new/[egg]">) {
  const t = useTranslations("servers.new");
  return (
    <div className="flex flex-col gap-6">
      <PageHeader
        title={t("formTitle", { game: data.egg.name })}
        description={t("formLead")}
        actions={
          <Button asChild variant="outline">
            <Link href="/servers/new">{t("change")}</Link>
          </Button>
        }
      />
      <BentoTile className="max-w-2xl">
        <ServerForm egg={data.egg} memory={data.memory} />
      </BentoTile>
    </div>
  );
}
