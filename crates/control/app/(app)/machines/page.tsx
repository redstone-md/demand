import type { PageProps } from "@volt/api";
import { Gauge, Plus, Server } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { MachineCard } from "@/components/machines/machine-card";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { PendingTokens } from "@/components/machines/pending-tokens";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Machines" };

/** The viewer's machines and the join commands still waiting for an agent. */
export default function MachinesPage({ data }: PageProps<"/machines">) {
  const t = useTranslations("machines");
  const room = useTranslations("room.limits");
  useAutoRefresh(2 * HEARTBEAT_SECONDS);
  const add = (
    <Button asChild>
      <Link href="/machines/new">
        <Plus /> {t("addMachine")}
      </Link>
    </Button>
  );
  const actions = (
    <>
      <Button asChild variant="outline">
        <Link href="/machines/limits">
          <Gauge /> {room("open")}
        </Link>
      </Button>
      {add}
    </>
  );
  const empty = data.machines.length === 0;
  return (
    <Page title={t("title")} description={t("lead")} actions={empty ? undefined : actions}>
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
        <ul className="grid gap-3.5 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.machines.map((machine) => (
            <MachineCard key={machine.id} machine={machine} />
          ))}
        </ul>
      )}
      {data.tokens.length > 0 && <PendingTokens tokens={data.tokens} />}
    </Page>
  );
}
