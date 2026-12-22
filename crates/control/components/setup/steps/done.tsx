import { finishSetup, powerServer } from "@volt/api";
import { Boxes, LayoutDashboard, Play, UserPlus } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { Confetti } from "../confetti";
import { Footer } from "../footer";
import { Frame } from "../frame";
import { Option } from "../option";
import { AddressCard, Glass } from "../stage/cards";
import type { StepProps } from "./step-props";

/** Addresses only a home network can reach. */
const PRIVATE = /^(10\.|127\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|localhost)/;

/** The end: the address for friends, and three ways to go on. */
export function DoneStep({ wizard, header, go }: StepProps) {
  const t = useTranslations("setup.done");
  const common = useTranslations("common");
  const message = useActionMessage();
  const { server, machines, cloudAccounts, games } = wizard;
  const [started, setStarted] = useState(false);
  const [error, setError] = useState<string>();
  // The address appears once the server has a machine; the start is worth watching too.
  useAutoRefresh(4);
  const canRun = machines.some((machine) => machine.online) || cloudAccounts.length > 0;
  const failed = server?.phase === "failed";
  const running = server?.phase === "online";
  const pressed = started || (server?.phase != null && server.phase !== "offline");
  const start = async () => {
    setStarted(true);
    setError(undefined);
    try {
      await powerServer({ id: server!.id, action: "start" });
    } catch (failure) {
      setStarted(false);
      setError(message(failure));
    }
  };
  const leave = (next: string) => void finishSetup({ next });
  return (
    <Frame
      id="done"
      title={server ? t("titleServer", { name: server.name }) : t("title")}
      text={!server ? t("text") : server.address ? t("textServer") : canRun ? t("noAddress") : t("noMachine")}
      header={header}
      scene={{ picture: server ? "forest" : "cherry", state: "online" }}
      stage={
        <>
          <Confetti />
          {server?.address ? (
            <AddressCard address={server.address} name={server.name} />
          ) : (
            <Glass className="text-center">
              <p className="text-2xl font-semibold @4xl/setup:text-4xl">{server?.name ?? "Demand"}</p>
            </Glass>
          )}
        </>
      }
      footer={
        <>
          <Footer onBack={server ? undefined : () => go("server")} />
          <Button size="lg" className="ml-auto h-11 min-w-40 @max-md/setup:flex-1" onClick={() => leave("/dashboard")}>
            {t("finish")}
          </Button>
        </>
      }
    >
      {server && (
        <div data-part="" className="grid gap-3">
          {server.address && (
            <div className="flex items-center gap-2 rounded-2xl border border-primary/50 bg-primary/10 p-2 pl-4">
              <span className="min-w-0 flex-1 truncate font-mono text-lg">{server.address}</span>
              <CopyButton text={server.address} label={common("copy")} copiedLabel={common("copied")} failedLabel={common("copyFailed")} />
            </div>
          )}
          {server.address && PRIVATE.test(server.address) && (
            <p className="text-sm leading-relaxed text-muted-foreground">{t("private", { port: server.address.split(":").at(-1)! })}</p>
          )}
          {canRun && (!pressed || failed) && (
            <Button variant="outline" size="lg" className="h-11" onClick={start}>
              <Play /> {t("start")}
            </Button>
          )}
          <p role="status" className="text-sm text-muted-foreground empty:hidden">
            {pressed && !failed && t(running ? "running" : "starting")}
          </p>
          {(error || failed) && (
            <p role="alert" className="text-sm text-danger">
              {error ?? t("failed")}
            </p>
          )}
        </div>
      )}
      <div className="grid gap-3">
        <h2 data-part="" className="text-sm font-medium text-muted-foreground">
          {t("next")}
        </h2>
        {server ? (
          <Option icon={<Boxes />} title={t("open.title")} text={t("open.text")} onClick={() => leave(`/servers/${server.id}`)} />
        ) : (
          <Option icon={<Boxes />} title={t("create.title")} text={t("create.text", { count: games.length })} onClick={() => leave("/servers/new")} />
        )}
        <Option icon={<UserPlus />} title={t("invite.title")} text={t("invite.text")} onClick={() => leave("/team")} />
        <Option icon={<LayoutDashboard />} title={t("look.title")} text={t("look.text")} onClick={() => leave("/dashboard")} />
      </div>
    </Frame>
  );
}
