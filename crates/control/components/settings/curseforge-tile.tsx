import { removeCurseforgeKey, saveCurseforgeKey, type KeySource } from "@volt/api";
import { CheckCircle2, ExternalLink, Flame, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const CONSOLE = "https://console.curseforge.com";
const STEPS = [0, 1, 2] as const;
const STATE = { environment: "environment", stored: "connected", builtin: "builtin" } as const;

/** The instance's CurseForge key: how to get one, whether it is set, replacing and removing it. */
export function CurseForgeTile({ source }: { source: KeySource }) {
  const t = useTranslations("admin.curseforge");
  const cancel = useTranslations("common")("cancel");
  const actionMessage = useActionMessage();
  const router = useRouter();
  const opener = useRef<HTMLButtonElement>(null);
  const [asking, setAsking] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const remove = async () => {
    setPending(true);
    setError(undefined);
    try {
      await removeCurseforgeKey();
      setAsking(false);
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(false);
    }
  };
  return (
    <section data-reveal className="rounded-2xl border bg-card p-5 @xl:p-6">
      <FormSection stacked title={t("title")} description={t("text")} icon={Flame}>
        <div className="grid gap-4">
          {source !== "none" ? (
            <div className="flex flex-wrap items-center gap-3 rounded-xl border border-primary/40 bg-primary/10 px-4 py-3">
              <CheckCircle2 className="size-4 shrink-0 text-link" aria-hidden="true" />
              <p className="min-w-0 flex-1 text-sm">{t(STATE[source])}</p>
              {source === "stored" && (
                <Button ref={opener} size="sm" variant="ghost" onClick={() => setAsking(true)}>
                  <Trash2 /> {t("remove")}
                </Button>
              )}
            </div>
          ) : (
            <ol className="grid gap-2 text-sm text-muted-foreground">
              {STEPS.map((step) => (
                <li key={step} className="flex items-center gap-2.5">
                  <span className="grid size-6 shrink-0 place-items-center rounded-full bg-primary/15 text-xs font-semibold text-link" aria-hidden="true">
                    {step + 1}
                  </span>
                  {t(`steps.${step}`)}
                </li>
              ))}
            </ol>
          )}
          {source !== "environment" && (
            <>
              <ActionForm
                key={source}
                action={saveCurseforgeKey}
                fields={[{ name: "key", label: t("label"), type: "password", autoComplete: "off" }]}
                submit={source === "stored" ? t("replace") : t("submit")}
              />
              <a href={CONSOLE} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1.5 justify-self-start text-sm text-link hover:underline">
                {t("open")} <ExternalLink className="size-3.5" aria-hidden="true" />
              </a>
            </>
          )}
        </div>
      </FormSection>
      <ConfirmDialog
        open={asking}
        title={t("removeTitle")}
        text={t("removeText")}
        confirm={t("remove")}
        cancel={cancel}
        pending={pending}
        error={error}
        destructive
        returnFocus={opener}
        onClose={() => setAsking(false)}
        onConfirm={() => void remove()}
      />
    </section>
  );
}
