import type { CloudMachineView } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { DetailList } from "@/components/app/detail-list";
import { formatMoment } from "@/components/machines/format";

/** Type, region, disk, address and instance id of a cloud machine. */
export function InstanceDetails({ machine, withAccount = false }: { machine: CloudMachineView; withAccount?: boolean }) {
  const t = useTranslations("clouds.machine");
  const providers = useTranslations("clouds.provider");
  const market = useTranslations("clouds.market");
  const locale = useLocale();
  const mono = (value?: string | null) => value && <span className="font-mono break-all">{value}</span>;
  return (
    <DetailList
      details={[
        ...(withAccount ? [{ id: "account", label: t("account"), value: `${machine.accountName} · ${providers(machine.provider)}` }] : []),
        { id: "type", label: t("type"), value: mono(machine.machineType) },
        { id: "market", label: market("label"), value: market(machine.market) },
        { id: "region", label: t("region"), value: mono(machine.region) },
        { id: "disk", label: t("disk"), value: t("diskSize", { size: machine.diskGb }) },
        { id: "address", label: t("address"), value: mono(machine.publicIp) },
        { id: "instance", label: t("instance"), value: mono(machine.instanceId) },
        { id: "created", label: t("created"), value: formatMoment(machine.createdAt, locale) },
      ]}
    />
  );
}
