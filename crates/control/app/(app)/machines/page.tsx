import type { PageProps } from "@volt/api";
import { Plus, Server } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { MachineCard } from "@/components/machines/machine-card";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { PendingTokens } from "@/components/machines/pending-tokens";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Machines" };

/** The viewer's machines and the join commands still waiting for an agent. */
export default function MachinesPage({ data }: PageProps<"/machines">) {
  const t = useTranslations("machines");
  useAutoRefresh(2 * HEARTBEAT_SECONDS);
  const add = (
    <Button asChild>
      <Link href="/machines/new">
        <Plus /> {t("addMachine")}
      </Link>
    </Button>
  );
  const empty = data.machines.length === 0;
  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} actions={empty ? undefined : add} />
      {empty ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Server />
            </EmptyMedia>
            <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("emptyText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>{add}</EmptyContent>
        </Empty>
      ) : (
        <ul className="grid gap-3.5 sm:grid-cols-2 xl:grid-cols-3">
          {data.machines.map((machine) => (
            <MachineCard key={machine.id} machine={machine} />
          ))}
        </ul>
      )}
      {data.tokens.length > 0 && <PendingTokens tokens={data.tokens} />}
    </div>
  );
}
