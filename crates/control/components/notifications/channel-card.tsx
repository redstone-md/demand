import { deleteNotificationChannel, saveNotificationChannel, testNotificationChannel, type ChannelView } from "@volt/api";
import { Send, SlidersHorizontal, Trash2 } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { ChannelEditor } from "./channel-editor";
import { ChatSetup } from "./chat-setup";
import { ServiceIcon } from "./service-icon";

type Work = "toggle" | "test" | "remove";

/** One channel: where it writes, whether it works, a test message, its settings and removal. */
export function ChannelCard({ channel }: { channel: ChannelView }) {
  const t = useTranslations("notifications");
  const cancel = useTranslations("common")("cancel");
  const router = useRouter();
  const actionMessage = useActionMessage();
  const [work, setWork] = useState<Work>();
  const [answer, setAnswer] = useState<{ failed: boolean; text?: string }>();
  const [dialog, setDialog] = useState<"editor" | "removal">();
  const { id, kind, name, enabled, language, events, setup, refused } = channel;
  const state = setup ? "waiting" : refused ? "refused" : enabled ? "on" : "off";

  const run = async (kind: Work, action: () => Promise<unknown>, done?: string) => {
    setWork(kind);
    setAnswer(undefined);
    try {
      await action();
      if (done) setAnswer({ failed: false, text: done });
      setDialog(undefined);
    } catch (failure) {
      setAnswer({ failed: true, text: actionMessage(failure) });
    } finally {
      setWork(undefined);
      // A failed test may have marked the channel, too.
      router.refresh();
    }
  };

  return (
    <li className="flex min-w-0 flex-col gap-4 rounded-2xl border bg-card p-5">
      <div className="flex items-start gap-3">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-primary/15 text-link">
          <ServiceIcon kind={kind} className="size-5" />
        </span>
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="truncate font-semibold">{name}</h3>
            <Badge variant={state === "refused" ? "destructive" : "secondary"}>{t(`status.${state}`)}</Badge>
          </div>
          <p className="truncate text-xs text-muted-foreground">
            {kind === "telegram" ? (setup ? `@${channel.bot}` : t("writes.telegram", { bot: channel.bot, place: channel.place })) : t("writes.discord")}
          </p>
          {!setup && (
            <p className="text-xs text-muted-foreground">
              {t("told", { count: events.filter((event) => event.on).length, total: events.length })}
            </p>
          )}
        </div>
        {!setup && (
          <Switch
            checked={enabled}
            disabled={work !== undefined}
            aria-label={t("toggle", { name })}
            className="pointer-coarse:relative pointer-coarse:after:absolute pointer-coarse:after:-inset-3"
            onCheckedChange={(on) => void run("toggle", () => saveNotificationChannel({ id, name, language, events, enabled: on }))}
          />
        )}
      </div>
      {setup && <ChatSetup channel={channel} links={setup} />}
      {refused && <p className="text-sm text-danger">{t(`refused.${refused}`)}</p>}
      <div className="mt-auto flex flex-wrap items-center gap-2 border-t pt-4">
        {!setup && (
          <>
            <Button size="sm" variant="outline" disabled={work !== undefined} onClick={() => void run("test", () => testNotificationChannel({ id }), t("tested"))}>
              {work === "test" ? <CubeSpinner /> : <Send />}
              {work === "test" ? t("testing") : t("test")}
            </Button>
            <Button size="sm" variant="ghost" onClick={() => setDialog("editor")}>
              <SlidersHorizontal /> {t("edit")}
            </Button>
          </>
        )}
        <Button size="sm" variant="ghost" className="ml-auto text-danger hover:bg-destructive/15" onClick={() => setDialog("removal")}>
          <Trash2 /> {t("remove")}
        </Button>
      </div>
      {/* A refusal says the same above the buttons. */}
      {answer && dialog !== "removal" && !(answer.failed && refused) && (
        <p role="status" className={answer.failed ? "text-sm text-danger" : "text-sm text-link"}>
          {answer.text}
        </p>
      )}
      {dialog === "editor" && <ChannelEditor channel={channel} onClose={() => setDialog(undefined)} />}
      <ConfirmDialog
        open={dialog === "removal"}
        title={t("removeTitle", { name })}
        text={t("removeText")}
        confirm={t("remove")}
        cancel={cancel}
        pending={work === "remove"}
        error={answer?.failed ? answer.text : undefined}
        destructive
        onClose={() => setDialog(undefined)}
        onConfirm={() => void run("remove", () => deleteNotificationChannel({ id }))}
      />
    </li>
  );
}
