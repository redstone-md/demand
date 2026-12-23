import { addDiscordChannel, addTelegramChannel, type ChannelKind } from "@volt/api";
import { useEffect, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";

import { ServiceIcon } from "./service-icon";

const BOT_FATHER = "https://t.me/BotFather";

interface ConnectChannelProps {
  kind: ChannelKind;
  /** The channel is there; its card shows what is left to do. */
  onConnected: () => void;
}

/** How to get a bot token or a webhook, and the one field to paste it in. */
export function ConnectChannel({ kind, onConnected }: ConnectChannelProps) {
  const t = useTranslations("notifications");
  const father = (words: ReactNode) => (
    <a href={BOT_FATHER} target="_blank" rel="noreferrer" className="text-link hover:underline">
      {words}
    </a>
  );
  const steps =
    kind === "telegram"
      ? [t.rich("telegram.steps.open", { link: father }), t("telegram.steps.name"), t("telegram.steps.copy")]
      : [t("discord.steps.open"), t("discord.steps.copy")];
  const connected = ({ id }: { id: string }) => <Connected key={id} onConnected={onConnected} />;
  return (
    <section className="grid max-w-3xl gap-5 rounded-2xl border bg-card p-5 @xl:p-6">
      <header className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-primary/15 text-link">
          <ServiceIcon kind={kind} className="size-5" />
        </span>
        <div className="min-w-0 space-y-1">
          <h2 className="font-semibold">{t("connect", { service: t(`services.${kind}`) })}</h2>
          <p className="text-sm text-muted-foreground">{t(`${kind}.lead`)}</p>
        </div>
      </header>
      <ol className="grid gap-2.5 text-sm">
        {steps.map((step, index) => (
          <li key={index} className="flex gap-3">
            <span className="grid size-6 shrink-0 place-items-center rounded-full bg-muted text-xs font-medium tabular-nums" aria-hidden="true">
              {index + 1}
            </span>
            <span className="min-w-0 pt-0.5">{step}</span>
          </li>
        ))}
      </ol>
      {kind === "telegram" ? (
        <ActionForm
          action={addTelegramChannel}
          fields={[{ name: "token", label: t("telegram.token"), type: "password", autoComplete: "off" }]}
          submit={t("telegram.submit")}
          result={connected}
        />
      ) : (
        <ActionForm
          action={addDiscordChannel}
          fields={[{ name: "url", label: t("discord.url"), type: "password", autoComplete: "off", hint: t("discord.hint") }]}
          submit={t("discord.submit")}
          result={connected}
        />
      )}
    </section>
  );
}

/** Leads on once, when a form's answer brought a new channel. */
function Connected({ onConnected }: { onConnected: () => void }) {
  useEffect(() => {
    onConnected();
    // Only a new channel leads on, not a new function.
  }, []);
  return null;
}
