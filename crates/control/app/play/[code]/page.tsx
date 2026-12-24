import type { PageProps } from "@volt/api";
import { Download } from "lucide-react";
import type { ReactNode } from "react";
import { useLocale, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { RELIC_DOWNLOAD } from "@/components/servers/launcher/relic";
import { Frame } from "@/components/setup/frame";
import { Glass } from "@/components/setup/stage/cards";
import { TopBar } from "@/components/setup/top-bar";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Join the game", robots: { index: false } };

/** Where an invited player starts: the launcher, the address and the code, in the order they are needed. */
export default function PlayPage({ data }: PageProps<"/play/[code]">) {
  const t = useTranslations("launcher.play");
  const locale = useLocale();
  const { invite, address, title } = data;
  if (!invite) {
    return (
      <Frame id="over" title={t("overTitle")} text={t("overText")} header={<TopBar />} scene={{ picture: "cherry", state: "asleep" }} stage={null}>
        {null}
      </Frame>
    );
  }
  const value = (text: string, label: string) => (
    <div className="flex h-11 min-w-0 items-center gap-1 rounded-xl border bg-background/60 pr-1 pl-4">
      <span className="min-w-0 flex-1 truncate font-mono font-semibold" title={text}>
        {text}
      </span>
      <CopyButton text={text} label={label} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
    </div>
  );
  const steps: [string, ReactNode][] = [
    [
      t("install"),
      <Button key="get" asChild size="lg" className="h-11 w-full">
        <a href={RELIC_DOWNLOAD} target="_blank" rel="noreferrer">
          <Download /> {t("download")}
        </a>
      </Button>,
    ],
    [t("add"), value(address, t("copyAddress"))],
    [invite.name ? t("registerNamed", { name: invite.name }) : t("register"), value(invite.code, t("copyCode"))],
  ];
  return (
    <Frame
      id="play"
      title={t("title", { name: title })}
      text={t("text")}
      header={<TopBar />}
      scene={{ picture: "cherry", state: "online" }}
      stage={
        invite.servers.length > 0 && (
          <Glass className="max-w-sm">
            <p className="text-sm text-white/70">{t("servers", { count: invite.servers.length })}</p>
            <p className="mt-1 line-clamp-3 text-xl font-semibold @4xl/setup:text-2xl">{new Intl.ListFormat(locale).format(invite.servers)}</p>
          </Glass>
        )
      }
    >
      <ol className="grid gap-3">
        {steps.map(([text, control], index) => (
          <li key={text} data-part="" className="grid gap-3 rounded-2xl border bg-card p-4">
            <p className="flex items-center gap-3 font-medium">
              <span className="grid size-7 shrink-0 place-items-center rounded-full bg-primary text-sm text-primary-foreground tabular-nums">{index + 1}</span>
              {text}
            </p>
            {control}
          </li>
        ))}
      </ol>
      <p data-part="" className="text-sm text-muted-foreground">
        {t("then")}
      </p>
    </Frame>
  );
}
