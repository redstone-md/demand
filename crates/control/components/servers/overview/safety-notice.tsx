import { deleteAsideFiles, resumeServer, useAsideFiles, type CopyView, type SafetyPanel, type ServerView } from "@volt/api";
import { CopyCheck } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useFormatter, useTranslations } from "use-intl";
import { useActionState } from "volt-rs/actions";

import { useNow } from "@/components/servers/console/use-now";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { formatBytes } from "@/components/machines/format";
import { useServerText } from "@/lib/i18n/server-text";

function useAgo(): (at: number) => string {
  const format = useFormatter();
  const now = useNow(15_000);
  return (at) => (now === null ? format.dateTime(new Date(at), { dateStyle: "short", timeStyle: "short" }) : format.relativeTime(new Date(at), new Date(now)));
}

function Line({ text, hint, children, error }: { text: string; hint: string; children: ReactNode; error?: string }) {
  return (
    <div role="status" data-reveal className="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-3 rounded-2xl border border-primary/40 bg-primary/10 px-4 py-3 text-sm @xl:px-5">
      <CopyCheck className="size-4 shrink-0 text-link @max-xl:hidden" aria-hidden="true" />
      <div className="grid min-w-0 flex-1 basis-72 gap-1">
        <p className="font-medium break-words">{text}</p>
        <p className="text-muted-foreground">{hint}</p>
        {error && (
          <p role="alert" className="text-danger">
            {error}
          </p>
        )}
      </div>
      <div className="flex flex-wrap gap-2">{children}</div>
    </div>
  );
}

/** Asks whether to start from the copy while the server's machine is off. */
export function ResumeNotice({ server, panel }: { server: ServerView; panel: SafetyPanel }) {
  const t = useTranslations("servers.safety");
  const [, resume, pending, error] = useActionState(resumeServer, null);
  const text = useServerText();
  const ago = useAgo();
  const { offer } = panel;
  if (!offer) return null;
  const { gone, onto, at, complete } = offer;
  const question = !onto || at == null ? t("offerBackup", { gone }) : complete ? t("offerComplete", { gone, onto }) : t("offer", { gone, onto, ago: ago(at) });
  return (
    <Line text={question} hint={complete ? t("text") : t("offerHint", { gone })} error={error ? text(error.message) : undefined}>
      <Button size="sm" disabled={pending} onClick={() => resume({ id: server.id })}>
        {t("start")}
      </Button>
    </Line>
  );
}

/** Files a machine kept while the server went on without it: the owner takes them back or lets them go. */
export function AsideNotice({ server, files }: { server: ServerView; files: CopyView }) {
  const t = useTranslations("servers.safety");
  const [asked, setAsked] = useState<"use" | "drop" | null>(null);
  const [, take, taking, takeError] = useActionState(useAsideFiles, null);
  const [, drop, dropping, dropError] = useActionState(deleteAsideFiles, null);
  const text = useServerText();
  const ago = useAgo();
  const { machine, machineId, at, bytes, online } = files;
  const using = asked === "use";
  const error = using ? takeError : dropError;
  return (
    <>
      <Line text={t("aside", { machine, ago: ago(at), size: formatBytes(bytes) })} hint={online ? t("asideHint") : t("offline", { machine })}>
        <Button size="sm" variant="outline" disabled={!online} onClick={() => setAsked("drop")}>
          {t("drop")}
        </Button>
        <Button size="sm" disabled={!online} onClick={() => setAsked("use")}>
          {t("use")}
        </Button>
      </Line>
      <ConfirmDialog
        open={asked !== null}
        title={t(using ? "useTitle" : "dropTitle", { machine })}
        text={using ? t("useText", { machine, ago: ago(at) }) : t("dropText")}
        confirm={t(using ? "use" : "drop")}
        cancel={t("cancel")}
        destructive={!using}
        pending={taking || dropping}
        error={error ? text(error.message) : undefined}
        onClose={() => setAsked(null)}
        onConfirm={() => (using ? take : drop)({ id: server.id, machineId })}
      />
    </>
  );
}
