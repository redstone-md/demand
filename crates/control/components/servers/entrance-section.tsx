import { setServerEntrance, type EntranceOffer, type ServerView } from "@volt/api";
import { DoorOpen } from "lucide-react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { joined } from "@/components/servers/address";

/** The server's lasting address at the entrance, or the offer of one that says what it would be. */
export function EntranceSection({ server, offer }: { server: ServerView; offer: EntranceOffer }) {
  const t = useTranslations("servers.entrance");
  const { machine, used } = offer;
  const address = joined(offer.address);
  return (
    <FormSection stacked title={t("title")} description={used ? t("text", { machine }) : t("offerText", { machine })} icon={DoorOpen}>
      <div className="grid gap-4">
        <div className="flex flex-wrap items-center gap-3 rounded-xl border bg-muted/40 px-4 py-3">
          <dl className="min-w-0 flex-1 space-y-0.5">
            <dt className="text-xs text-muted-foreground">{t(used ? "address" : "offerAddress")}</dt>
            <dd className="break-all font-mono text-sm font-semibold">{address ?? t("unknown", { machine })}</dd>
          </dl>
          {used && address && <CopyButton text={address} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} />}
        </div>
        <ActionForm
          action={setServerEntrance}
          hidden={{ id: server.id, on: used ? "" : "on" }}
          submit={t(used ? "leave" : "use")}
          variant={used ? "outline" : "default"}
        />
      </div>
    </FormSection>
  );
}
