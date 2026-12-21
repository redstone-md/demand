import type { PageProps } from "@volt/api";
import { Cloud, Coins, KeyRound, Plus, Server } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { Page } from "@/components/app/page";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { AccountList } from "@/components/clouds/account-list";
import { CloudMachineCard } from "@/components/clouds/cloud-machine-card";
import { CreditsList } from "@/components/clouds/credits-list";
import { isChanging } from "@/components/clouds/instance-badge";
import { SpendingTiles } from "@/components/clouds/spending-tiles";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Clouds" };

/** Seconds between refreshes while an instance boots or stops. */
const BUSY_REFRESH_SECONDS = 3;

/** Connected cloud accounts and the machines Demand created in them. */
export default function CloudsPage({ data }: PageProps<"/clouds">) {
  const t = useTranslations("clouds");
  useAutoRefresh(data.machines.some((machine) => isChanging(machine.state)) ? BUSY_REFRESH_SECONDS : 2 * HEARTBEAT_SECONDS);
  const connect = (variant: "default" | "outline") => (
    <Button asChild variant={variant}>
      <Link href="/clouds/new">
        <Plus /> {t("addAccount")}
      </Link>
    </Button>
  );
  if (data.accounts.length === 0) {
    return (
      <Page title={t("title")} description={t("lead")}>
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Cloud />
            </EmptyMedia>
            <EmptyTitle>{t("noAccountsTitle")}</EmptyTitle>
            <EmptyDescription>{t("noAccountsText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>{connect("default")}</EmptyContent>
        </Empty>
      </Page>
    );
  }
  return (
    <Page
      fill
      title={t("title")}
      description={t("lead")}
      actions={
        <Button asChild>
          <Link href="/machines/new/cloud">
            <Server /> {t("createMachine")}
          </Link>
        </Button>
      }
    >
      <SpendingTiles spending={data.spending} />
      <SettingsPanes
        bare
        label={t("title")}
        name="clouds"
        panes={[
          { id: "machines", label: t("machines"), icon: Server },
          { id: "accounts", label: t("accounts"), icon: KeyRound },
          { id: "credits", label: t("credits.title"), icon: Coins },
        ]}
      >
        {(open) => (
          <>
            <Pane bare open={open === "machines"}>
          {data.machines.length === 0 ? (
            <p className="rounded-2xl border border-dashed px-5 py-4 text-sm text-muted-foreground">{t("noMachines")}</p>
          ) : (
            <ul className="grid gap-3.5 *:only:col-span-full @5xl:grid-cols-2">
              {data.machines.map((machine) => (
                <CloudMachineCard key={machine.machineId} machine={machine} />
              ))}
            </ul>
          )}
            </Pane>
            <Pane bare open={open === "accounts"}>
              <BentoTile title={t("accounts")} icon={Cloud}>
                <AccountList accounts={data.accounts} />
                {connect("outline")}
              </BentoTile>
            </Pane>
            <Pane bare open={open === "credits"}>
              <CreditsList accounts={data.accounts} spending={data.spending.accounts} />
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
