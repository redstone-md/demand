import { checkStorageTarget, deleteStorageTarget, type TargetView } from "@volt/api";
import { Cloud, HardDrive, Loader2, PlugZap, ShieldCheck, Trash2 } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { RecoveryKitLink } from "@/components/storage/recovery-kit-link";
import { SpaceBar } from "@/components/storage/space-bar";
import { OwnerBadge } from "@/components/team/owner-badge";

type Status = { tone: "ok" | "error"; text: string } | null;

/** One storage target: where it writes, its space, a connection test run from one of the owner's machines, the
 * recovery kit, and delete. Demand storage comes with the account and cannot be deleted. */
export function TargetCard({ target }: { target: TargetView }) {
  const t = useTranslations("storage");
  const locale = useLocale();
  const router = useRouter();
  const [checking, setChecking] = useState(false);
  const [status, setStatus] = useState<Status>(null);
  const [confirm, setConfirm] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState<string>();
  const Icon = target.kind === "local" ? HardDrive : target.kind === "managed" ? ShieldCheck : Cloud;
  const managed = target.kind === "managed";
  const added = new Date(target.createdAt * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });

  const check = async () => {
    setChecking(true);
    setStatus(null);
    try {
      const { message } = await checkStorageTarget({ id: target.id });
      setStatus({ tone: "ok", text: t("checked", { machine: message }) });
    } catch (error) {
      setStatus({ tone: "error", text: error instanceof Error ? error.message : String(error) });
    } finally {
      setChecking(false);
    }
  };

  const remove = async () => {
    setDeleting(true);
    setDeleteError(undefined);
    try {
      await deleteStorageTarget({ id: target.id });
      setConfirm(false);
      router.refresh();
    } catch (error) {
      setDeleteError(error instanceof Error ? error.message : String(error));
    } finally {
      setDeleting(false);
    }
  };

  return (
    <li className="flex min-w-0 flex-col gap-4 rounded-2xl border bg-card p-5">
      <div className="flex items-start gap-3">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-primary/15 text-primary">
          <Icon className="size-5" aria-hidden="true" />
        </span>
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="truncate font-semibold">{target.name}</h3>
            <Badge variant="secondary">{t(`kinds.${target.kind}`)}</Badge>
            <OwnerBadge owner={target.owner} />
          </div>
          {managed ? (
            <p className="text-xs text-muted-foreground">{t("managedText")}</p>
          ) : (
            <p className="truncate font-mono text-xs text-muted-foreground">{target.location}</p>
          )}
          {target.endpoint && <p className="truncate font-mono text-xs text-muted-foreground">{target.endpoint}</p>}
        </div>
      </div>
      {target.space && <SpaceBar space={target.space} kind={target.kind} />}
      <RecoveryKitLink href={`/api/storage/${encodeURIComponent(target.id)}/recovery-kit`} id={`target-${target.id}`} />
      <div className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t pt-4">
        <span className="text-xs text-muted-foreground">{t("added", { date: added })}</span>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" onClick={check} disabled={checking}>
            {checking ? <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" /> : <PlugZap />}
            {checking ? t("checking") : t("check")}
          </Button>
          {!managed && (
            <Button size="sm" variant="ghost" className="text-danger hover:bg-destructive/15" onClick={() => setConfirm(true)}>
              <Trash2 /> {t("remove")}
            </Button>
          )}
        </div>
      </div>
      {status && (
        <p role="status" className={status.tone === "ok" ? "text-sm text-link" : "text-sm text-danger"}>
          {status.text}
        </p>
      )}
      <ConfirmDialog
        open={confirm}
        title={t("removeTitle", { name: target.name })}
        text={t("removeText")}
        confirm={t("remove")}
        cancel={t("cancel")}
        pending={deleting}
        error={deleteError}
        destructive
        onClose={() => setConfirm(false)}
        onConfirm={remove}
      />
    </li>
  );
}
