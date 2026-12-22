import { Cloud, Monitor } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { OsIcon } from "@/components/machines/os-icon";
import { useAutoRefresh } from "@/components/machines/use-auto-refresh";

import { Footer } from "../footer";
import { Frame } from "../frame";
import { Option, Ready } from "../option";
import { PoolCard } from "../stage/cards";
import { AddCloud } from "./add-cloud";
import { AddComputer } from "./add-computer";
import type { StepProps } from "./step-props";

/** The machines games run on: a pool that grows, not a choice. */
export function MachinesStep({ wizard, header, go }: StepProps) {
  const t = useTranslations("setup.machine");
  const [adding, setAdding] = useState<"computer" | "cloud" | null>(null);
  const { machines, cloudAccounts: accounts, clouds, joining } = wizard;
  // Quick enough to see a machine arrive.
  useAutoRefresh(3);
  const known = useRef(accounts.length);
  useEffect(() => {
    // A connected cloud comes back as new data: its form has done its work.
    if (accounts.length > known.current) setAdding(null);
    known.current = accounts.length;
  }, [accounts.length]);

  const shared = { header, scene: { picture: "mesa" as const, state: machines.some((machine) => machine.online) ? ("online" as const) : ("asleep" as const) } };
  const pool = <PoolCard machines={machines} accounts={accounts} />;
  const back = () => setAdding(null);
  if (adding === "computer") return <AddComputer {...shared} stage={pool} machines={machines} onBack={back} onDone={back} />;
  if (adding === "cloud") return <AddCloud {...shared} clouds={clouds} onBack={back} />;
  const empty = machines.length === 0 && accounts.length === 0;
  return (
    <Frame {...shared} id="machines" title={t("title")} text={t("text")} stage={pool} footer={<Footer onNext={() => go("backups")} skips={empty} />}>
      <div className="grid gap-3">
        <ul className="grid gap-3 empty:hidden" aria-live="polite">
          {machines.map((machine) => (
            <Ready
              key={machine.id}
              icon={<OsIcon distribution={machine.facts.distribution} os={machine.facts.os} className="size-11" />}
              title={machine.name}
              text={[machine.online ? t("online") : t("offline"), formatBytes(machine.facts.memoryBytes)].join(" · ")}
              waits={!machine.online}
            />
          ))}
          {accounts.map((account) => (
            <Ready key={account.id} icon={<Cloud className="text-info" />} title={account.name} text={t("cloudReady")} />
          ))}
          {joining && machines.length === 0 && <Ready icon={<Monitor />} title={t("joining")} text={t("poolEmpty")} waits />}
        </ul>
        <h2 data-part="" className="mt-1 text-sm font-medium text-muted-foreground">
          {t("add")}
        </h2>
        <Option icon={<Monitor />} title={t("computer.title")} text={t("computer.text")} onClick={() => setAdding("computer")} />
        {clouds.length > 0 && <Option icon={<Cloud />} title={t("cloud.title")} text={t("cloud.text")} onClick={() => setAdding("cloud")} />}
      </div>
    </Frame>
  );
}
