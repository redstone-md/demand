import { addServerPort, removeServerPort, type ServerView } from "@volt/api";
import { EthernetPort, Plus, X } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { SettingCard } from "@/components/app/setting-card";
import { SettingRow, SettingRows } from "@/components/app/setting-row";
import { useRowAction } from "@/components/app/use-row-action";
import { ActionForm } from "@/components/forms/action-form";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";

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
  const { busy, run, alert } = useRowAction();
  const [adding, setAdding] = useState(false);
  const own = new Map(server.ownPorts.map(({ port, name }) => [port, name]));
  // The game keeps its own port open, whatever the owner called that number before.
  const nameOf = (port: number) => (port === server.port ? undefined : own.get(port));

  return (
    <SettingCard
      title={t("title")}
      description={t("text")}
      icon={EthernetPort}
      action={
        <Button size="sm" variant="outline" onClick={() => setAdding(true)}>
          <Plus /> {t("add")}
        </Button>
      }
    >
      <SettingRows>
        {[server.port, ...server.extraPorts].map((port) => (
          <SettingRow key={port} title={<span className="font-mono tabular-nums">{port}</span>} detail={nameOf(port) ?? t(port === server.port ? "game" : "extra")}>
            {nameOf(port) !== undefined && (
              <Button variant="ghost" size="icon" disabled={busy.includes(String(port))} aria-label={t("remove", { port: String(port) })} onClick={() => run(String(port), () => removeServerPort({ id: server.id, port }))}>
                {busy.includes(String(port)) ? <CubeSpinner /> : <X />}
              </Button>
            )}
          </SettingRow>
        ))}
      </SettingRows>
      {alert}
      {own.size > 0 && <p className="text-xs text-muted-foreground">{t("restart")}</p>}
      {adding && <NewPort server={server} onClose={() => setAdding(false)} />}
    </SettingCard>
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
