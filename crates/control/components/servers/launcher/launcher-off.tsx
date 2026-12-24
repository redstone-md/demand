import { setLauncher, type LauncherView, type ServerView } from "@volt/api";
import { Package, Rocket, ShieldCheck, Sunrise, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { AddressProblem } from "@/components/servers/launcher/address-problem";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const POINTS = [
  { id: "mods", icon: Package },
  { id: "names", icon: ShieldCheck },
  { id: "start", icon: Sunrise },
] as const;

interface LauncherOffProps {
  server: ServerView;
  view: LauncherView;
  onView: (view: LauncherView) => void;
}

/** What the launcher does, and the question before it is turned on, since it changes who can join. */
export function LauncherOff({ server, view, onView }: LauncherOffProps) {
  const t = useTranslations("launcher");
  const actionMessage = useActionMessage();
  const [asked, setAsked] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const turnOn = async () => {
    setPending(true);
    setError(undefined);
    try {
      const next = await setLauncher({ id: server.id, enabled: true, description: view.description, ownMods: view.ownMods, starts: view.starts });
      setAsked(false);
      onView(next);
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(false);
    }
  };
  const ids = view.checksAccounts === false ? "keeps" : view.checksAccounts ? "changes" : "unknown";
  return (
    <section className="@container flex min-h-0 flex-1 flex-col justify-center gap-8 rounded-2xl border bg-card p-6 @2xl:p-10">
      <div className="mx-auto grid max-w-xl justify-items-center gap-4 text-center">
        <span className="grid size-14 place-items-center rounded-2xl bg-primary/20 text-link">
          <Rocket className="size-7" aria-hidden="true" />
        </span>
        <h2 className="text-2xl font-semibold tracking-tight text-balance">{t("off.title")}</h2>
        <p className="text-balance text-muted-foreground">{t("off.text")}</p>
        <Button size="lg" onClick={() => setAsked(true)}>
          <Rocket /> {t("off.turnOn")}
        </Button>
        <AddressProblem problem={view.problem} />
      </div>
      <ul className="mx-auto grid w-full max-w-4xl gap-3 @2xl:grid-cols-3">
        {POINTS.map(({ id, icon: Icon }) => (
          <li key={id} className="grid content-start gap-1.5 rounded-xl border bg-background/40 p-4">
            <Icon className="mb-1 size-5 text-link" aria-hidden="true" />
            <h3 className="text-sm font-medium">{t(`off.${id}.title`)}</h3>
            <p className="text-sm text-muted-foreground">{t(`off.${id}.text`)}</p>
          </li>
        ))}
      </ul>
      <ConfirmDialog
        open={asked}
        title={t("confirm.title")}
        text={t("confirm.text")}
        confirm={t("confirm.submit")}
        cancel={t("confirm.cancel")}
        pending={pending}
        error={error}
        onClose={() => setAsked(false)}
        onConfirm={() => void turnOn()}
      >
        {ids === "keeps" ? (
          <p className="flex items-start gap-2 rounded-xl border bg-muted/40 px-4 py-3 text-sm">
            <ShieldCheck className="mt-0.5 size-4 shrink-0 text-link" aria-hidden="true" /> {t("confirm.keeps")}
          </p>
        ) : (
          <p className="flex items-start gap-2 rounded-xl border border-chart-4/30 bg-chart-4/10 px-4 py-3 text-sm">
            <TriangleAlert className="mt-0.5 size-4 shrink-0 text-chart-4" aria-hidden="true" /> {t(`confirm.${ids}`)}
          </p>
        )}
      </ConfirmDialog>
    </section>
  );
}
