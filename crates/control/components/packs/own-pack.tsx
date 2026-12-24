import { deleteSavedPack, planPack, type PackCard } from "@volt/api";
import { Download, Trash2 } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { PackFacts } from "@/components/packs/pack-facts";
import { RichText } from "@/components/packs/rich-text";
import { useLoaded } from "@/components/packs/use-loaded";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** What a pack the reader keeps is made of. */
export function OwnPack({ id, about }: { id: string; about?: string }) {
  const plan = useLoaded(id, () => planPack({ source: "file", project: id, version: id }));
  return (
    <div className="@container grid min-h-0 gap-5 overflow-y-auto px-5 py-5 sm:px-6">
      {about?.trim() && <RichText html={about} />}
      {plan.error ? (
        <p role="alert" className="text-sm text-danger">
          {plan.error}
        </p>
      ) : (
        <PackFacts plan={plan.value} className="@max-5xl:grid-cols-2 @lg:@max-5xl:grid-cols-3" />
      )}
    </div>
  );
}

/** Download and deletion of a pack the reader keeps. */
export function OwnPackActions({ pack, onDeleted }: { pack: PackCard; onDeleted: () => void }) {
  const t = useTranslations("packs.own");
  const common = useTranslations("common");
  const actionMessage = useActionMessage();
  const [asking, setAsking] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const remove = async () => {
    setPending(true);
    setError(undefined);
    try {
      await deleteSavedPack({ id: pack.id });
      onDeleted();
    } catch (failure) {
      setError(actionMessage(failure));
      setPending(false);
    }
  };
  return (
    <div className="flex items-center gap-2">
      <Button asChild variant="outline">
        <a href={`/api/packs/${pack.id}/file`} download>
          <Download /> {t("download")}
        </a>
      </Button>
      <Button size="icon" variant="ghost" onClick={() => setAsking(true)} aria-label={t("delete")} title={t("delete")}>
        <Trash2 />
      </Button>
      <ConfirmDialog
        open={asking}
        title={t("deleteTitle", { pack: pack.title })}
        text={t("deleteText")}
        confirm={t("delete")}
        cancel={common("cancel")}
        pending={pending}
        error={error}
        destructive
        onClose={() => setAsking(false)}
        onConfirm={() => void remove()}
      />
    </div>
  );
}
