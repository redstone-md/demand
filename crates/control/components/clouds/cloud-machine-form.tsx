import { createCloudMachine, type AccountOffers } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { useMarketOptions } from "@/components/clouds/market";
import { formatUsd, perHour } from "@/components/clouds/money";
import { ActionForm } from "@/components/forms/action-form";
import { useFormValues } from "@/components/forms/use-form-values";
import { formatBytes } from "@/components/machines/format";

const MIB = 1024 * 1024;

/** The form of a new cloud machine: its types, disk sizes and prices follow the account chosen. */
export function CloudMachineForm({ accounts }: { accounts: AccountOffers[] }) {
  const t = useTranslations("clouds.create");
  const providers = useTranslations("clouds.provider");
  const locale = useLocale();
  const marketOptions = useMarketOptions();
  const [anchor, values] = useFormValues({ account: accounts[0].account.id, machineType: "", market: "ondemand", diskGb: "" });
  const { account, offers, disk, pricedOn } = accounts.find((choice) => choice.account.id === values.account) ?? accounts[0];
  // A type the newly chosen account does not have leaves the select on its first option.
  const offer = offers.find((choice) => choice.name === values.machineType) ?? offers[0];
  const spot = values.market === "spot";
  const price = offer && perHour(offer, spot ? "spot" : "ondemand");
  const diskPrice = (offer?.diskGbPerMonth ?? 0) * (Number(values.diskGb) || disk.default);
  return (
    <ActionForm
      action={createCloudMachine}
      submit={t("submit")}
      fields={[
        {
          name: "account",
          label: t("account"),
          options: accounts.map((choice) => ({
            value: choice.account.id,
            label: `${choice.account.name} · ${providers(choice.account.provider)} · ${choice.account.region}`,
          })),
        },
        { name: "name", label: t("name"), hint: t("nameHint") },
        {
          name: "machineType",
          label: t("type"),
          hint: t(`typeHint.${account.provider}`),
          options: offers.map((choice) => ({
            value: choice.name,
            label: t("offer", { name: choice.name, cpus: choice.cpus, memory: formatBytes(choice.memoryMb * MIB), arch: choice.arch }),
          })),
        },
        { name: "market", label: t("market"), hint: t("marketHint"), options: marketOptions(offer) },
        {
          name: "diskGb",
          label: t("disk"),
          hint: t("diskHint", { min: disk.min, max: disk.max }),
          type: "number",
          min: disk.min,
          max: disk.max,
          defaultValue: String(disk.default),
        },
      ]}
    >
      <div ref={anchor} className="grid gap-1 rounded-xl border border-primary/40 bg-primary/10 p-4 text-sm">
        <p className="font-medium">{price == null ? t("priceUnknown") : t("price", { price: formatUsd(price, locale) })}</p>
        <p>{t("diskPrice", { price: formatUsd(diskPrice, locale) })}</p>
        <p className="text-xs text-muted-foreground">{t(spot ? `spotNote.${account.provider}` : "priceNote", { date: pricedOn })}</p>
      </div>
    </ActionForm>
  );
}
