import { removeDnsZone, type ZoneView } from "@volt/api";
import { Globe, KeyRound, Trash2 } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { OwnerBadge } from "@/components/team/owner-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { ReplaceTokenDialog } from "./replace-token-dialog";

/** One connected zone: its provider, how many servers are named in it, its token and removal. A zone servers use is removed
 * only together with their records, which the dialog says. */
export function ZoneCard({ zone }: { zone: ZoneView }) {
  const actionMessage = useActionMessage();
  const t = useTranslations("domains");
  const locale = useLocale();
  const router = useRouter();
  const [confirm, setConfirm] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const added = new Date(zone.createdAt * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });
  const used = zone.servers > 0;

  const remove = async () => {
    setPending(true);
    setError(undefined);
    try {
      await removeDnsZone({ id: zone.id, purge: used });
      setConfirm(false);
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(false);
    }
  };

  return (
    <li className="flex min-w-0 flex-col gap-4 rounded-2xl border bg-card p-5">
      <div className="flex items-start gap-3">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-primary/15 text-link">
          <Globe className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="truncate font-mono font-semibold">{zone.name}</h3>
            <Badge variant="secondary">{t(`providers.${zone.provider}`)}</Badge>
            <OwnerBadge owner={zone.owner} />
          </div>
          <p className="text-xs text-muted-foreground">{t("servers", { count: zone.servers })}</p>
        </div>
      </div>
      <div className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t pt-4">
        <span className="text-xs text-muted-foreground">{t("added", { date: added })}</span>
        <div className="flex flex-wrap gap-1">
          <ReplaceTokenDialog zone={zone}>
            <Button size="sm" variant="ghost">
              <KeyRound /> {t("replace.open")}
            </Button>
          </ReplaceTokenDialog>
          <Button size="sm" variant="ghost" className="text-danger hover:bg-destructive/15" onClick={() => setConfirm(true)}>
            <Trash2 /> {t("remove")}
          </Button>
        </div>
      </div>
      <ConfirmDialog
        open={confirm}
        title={t("removeTitle", { name: zone.name })}
        text={used ? t("removeUsed", { count: zone.servers }) : t("removeText")}
        confirm={used ? t("removeWithRecords") : t("remove")}
        cancel={t("cancel")}
        pending={pending}
        error={error}
        destructive
        onClose={() => setConfirm(false)}
        onConfirm={remove}
      />
    </li>
  );
}
