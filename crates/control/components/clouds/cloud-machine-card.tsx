import type { CloudMachineView } from "@volt/api";
import { ArrowUpRight, Cloud } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { InstanceActions } from "@/components/clouds/instance-actions";
import { InstanceBadge } from "@/components/clouds/instance-badge";
import { InstanceDetails } from "@/components/clouds/instance-details";
import { ReclaimedNotice } from "@/components/clouds/reclaimed-notice";
import { Button } from "@/components/ui/button";
import { OwnerBadge } from "@/components/team/owner-badge";
import { useServerText } from "@/lib/i18n/server-text";

/** One cloud machine on the Clouds page: its state, where it runs and its power controls. */
export function CloudMachineCard({ machine }: { machine: CloudMachineView }) {
  const t = useTranslations("clouds.machine");
  const serverText = useServerText();
  return (
    <li className="flex min-w-0 flex-col gap-4 rounded-2xl border bg-card p-5">
      <div className="flex items-start gap-3">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-xl border bg-muted/40" aria-hidden="true">
          <Cloud className="size-5 text-muted-foreground" />
        </span>
        <div className="min-w-0 flex-1">
          <h3 className="truncate font-semibold">{machine.name}</h3>
          <p className="truncate text-sm text-muted-foreground">{machine.accountName}</p>
        </div>
        <div className="flex shrink-0 flex-col items-end gap-1.5">
          <InstanceBadge state={machine.state} />
          <OwnerBadge owner={machine.owner} />
        </div>
      </div>
      {machine.error && <p className="text-sm text-muted-foreground">{t("unknownState", { error: serverText(machine.error) })}</p>}
      <ReclaimedNotice at={machine.interruptedAt} place="machine" />
      <InstanceDetails machine={machine} />
      <div className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t pt-3">
        {machine.enrolled ? (
          <Button asChild size="sm" variant="ghost">
            <Link href={`/machines/${machine.machineId}`}>
              {t("open")} <ArrowUpRight />
            </Link>
          </Button>
        ) : (
          <p className="text-sm text-muted-foreground">{t("enrolling")}</p>
        )}
        <InstanceActions machine={machine} />
      </div>
    </li>
  );
}
