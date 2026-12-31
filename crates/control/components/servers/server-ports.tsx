import { addServerPort, removeServerPort, type ServerView } from "@volt/api";
import { EthernetPort, Plus, X } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { ActionForm } from "@/components/forms/action-form";
import { FormSection } from "@/components/forms/form-section";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** What owners of Minecraft servers open a port for, by its usual number, and where the mod keeps that number. */
const MINECRAFT = [
  { name: "Simple Voice Chat", port: 24454, where: "simple" },
  { name: "Plasmo Voice", port: 24455, where: "plasmo" },
  { name: "Geyser", port: 19132, where: "file" },
  { name: "BlueMap", port: 8100, where: "file" },
  { name: "Dynmap", port: 8123, where: "file" },
] as const;

/** The Ports section of a server's settings: the game's own ones, and those its owner opened. */
export function ServerPorts({ server }: { server: ServerView }) {
  const t = useTranslations("servers.ports");
  const actionMessage = useActionMessage();
  const router = useRouter();
  const [adding, setAdding] = useState(false);
  const [closing, setClosing] = useState<number>();
  const [error, setError] = useState<string>();
  const own = new Map(server.ownPorts.map(({ port, name }) => [port, name]));
  // The game keeps its own port open, whatever the owner called that number before.
  const nameOf = (port: number) => (port === server.port ? undefined : own.get(port));

  const close = async (port: number) => {
    setClosing(port);
    setError(undefined);
    try {
      await removeServerPort({ id: server.id, port });
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setClosing(undefined);
    }
  };

  return (
    <FormSection title={t("title")} description={t("text")} icon={EthernetPort}>
      <div className="grid gap-4">
        <ul className="grid gap-2">
          {[server.port, ...server.extraPorts].map((port) => (
            <li key={port} className="flex min-h-14 items-center gap-3 rounded-xl border bg-muted/40 py-2 pr-2 pl-4">
              <span className="w-14 shrink-0 font-mono text-sm font-medium tabular-nums">{port}</span>
              <span title={nameOf(port)} className="min-w-0 flex-1 truncate text-sm text-muted-foreground">{nameOf(port) ?? t(port === server.port ? "game" : "extra")}</span>
              {nameOf(port) !== undefined && (
                <Button variant="ghost" size="icon" disabled={closing === port} aria-label={t("remove", { port: String(port) })} onClick={() => close(port)}>
                  {closing === port ? <CubeSpinner /> : <X />}
                </Button>
              )}
            </li>
          ))}
        </ul>
        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
          <Button variant="outline" onClick={() => setAdding(true)}>
            <Plus />
            {t("add")}
          </Button>
          {own.size > 0 && <p className="text-xs text-muted-foreground">{t("restart")}</p>}
        </div>
        {adding && <NewPort server={server} onClose={() => setAdding(false)} />}
      </div>
    </FormSection>
  );
}

function NewPort({ server, onClose }: { server: ServerView; onClose: () => void }) {
  const t = useTranslations("servers.ports");
  const [ready, setReady] = useState<(typeof MINECRAFT)[number]>();
  const taken = new Set([server.port, ...server.extraPorts]);
  const choices = server.game.startsWith("Minecraft") ? MINECRAFT.filter((choice) => !taken.has(choice.port)) : [];
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("newTitle")}</DialogTitle>
          <DialogDescription>{t("dialogText")}</DialogDescription>
        </DialogHeader>
        {choices.length > 0 && (
          <div role="group" aria-label={t("ready")} className="flex flex-wrap gap-2">
            {choices.map((choice) => (
              <Button key={choice.name} type="button" size="sm" variant={ready === choice ? "secondary" : "outline"} aria-pressed={ready === choice} onClick={() => setReady(choice)}>
                {choice.name}
              </Button>
            ))}
          </div>
        )}
        {/* A ready choice fills the fields anew. */}
        <ActionForm
          key={ready?.name}
          action={addServerPort}
          hidden={{ id: server.id }}
          submit={t("save")}
          onDone={onClose}
          fields={[
            { name: "name", label: t("name"), maxLength: 40, defaultValue: ready?.name ?? "" },
            { name: "port", label: t("number"), type: "number", min: 1024, max: 65535, defaultValue: ready ? String(ready.port) : "", hint: ready ? t(`where.${ready.where}`) : t("numberHint") },
          ]}
        />
      </DialogContent>
    </Dialog>
  );
}
