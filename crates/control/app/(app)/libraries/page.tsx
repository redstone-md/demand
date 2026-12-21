import type { PageProps } from "@volt/api";
import { Library, Plus } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { LibraryCard } from "@/components/libraries/library-card";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Libraries" };

/** The viewer's libraries and those they see servers of. */
export default function LibrariesPage({ data }: PageProps<"/libraries">) {
  const t = useTranslations("libraries");
  useAutoRefresh(HEARTBEAT_SECONDS);
  const newLibrary = (
    <Button asChild>
      <Link href="/libraries/new">
        <Plus /> {t("newLibrary")}
      </Link>
    </Button>
  );
  return (
    <Page title={t("title")} description={t("lead")} actions={data.libraries.length > 0 ? newLibrary : undefined}>
      {data.libraries.length > 0 ? (
        <ul className="grid gap-3.5 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.libraries.map((library) => (
            <LibraryCard key={library.id} library={library} />
          ))}
        </ul>
      ) : (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Library />
            </EmptyMedia>
            <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("emptyText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>{newLibrary}</EmptyContent>
        </Empty>
      )}
    </Page>
  );
}
