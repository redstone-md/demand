import type { LucideIcon } from "lucide-react";
import { BookOpen } from "lucide-react";
import { useTranslations } from "use-intl";

import { PageHeader } from "@/components/app/page-header";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { repoUrl } from "@/lib/site";

/** Catalogue namespaces of the domain pages; each has `title`, `lead`, `emptyTitle` and `emptyText`. */
export type DomainNamespace = "servers" | "libraries" | "machines" | "storage";

interface DomainEmptyPageProps {
  namespace: DomainNamespace;
  icon: LucideIcon;
  /** The domain's guide under `docs/domains/`. */
  doc: string;
}

/** A domain page before its module exists: the header and an empty state that links the domain's guide. */
export function DomainEmptyPage({ namespace, icon: Icon, doc }: DomainEmptyPageProps) {
  const t = useTranslations(namespace);
  const common = useTranslations("common");
  return (
    <>
      <PageHeader title={t("title")} description={t("lead")} />
      <Empty className="border border-dashed">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Icon />
          </EmptyMedia>
          <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
          <EmptyDescription>{t("emptyText")}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Badge variant="secondary">{common("comingSoon")}</Badge>
          <Button asChild variant="outline" size="sm">
            <a href={`${repoUrl}/blob/main/docs/domains/${doc}.md`}>
              <BookOpen />
              {common("readDocs")}
            </a>
          </Button>
        </EmptyContent>
      </Empty>
    </>
  );
}
