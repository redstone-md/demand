import type { EggForm, ServerView } from "@volt/api";
import { Container, MemoryStick, Power } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { formatMemory } from "@/components/servers/memory";
import { ServerTabs, type ServerTab } from "@/components/servers/server-tabs";
import { StateBadge } from "@/components/servers/state-badge";
import { highlights, imageLabel } from "@/components/servers/variables";
import { Button } from "@/components/ui/button";

interface ServerShellProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  tab: ServerTab;
  children: ReactNode;
}

/** The frame of every tab of a server: the game's banner, name, a short summary, the tabs, then the tab. */
export function ServerShell({ server, egg, tab, children }: ServerShellProps) {
  const t = useTranslations("servers.detail");
  const facts = [
    { id: "memory", icon: MemoryStick, label: t("memory"), value: formatMemory(server.memoryMb) },
    { id: "image", icon: Container, label: t("image"), value: imageLabel(egg, server.image) },
    ...highlights(egg?.variables ?? []).map((variable) => ({
      id: variable.field,
      icon: undefined,
      label: variable.name,
      value: variable.value,
    })),
  ];
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <header className="overflow-hidden rounded-2xl border bg-card">
        <GameBanner name={server.eggName} seed={server.eggId} className="h-24 sm:h-32" />
        <div className="flex flex-col gap-4 px-5 sm:px-6">
          <div className="flex flex-wrap items-end gap-4">
            <GameIcon
              name={server.eggName}
              seed={server.eggId}
              className="-mt-10 size-20 rounded-2xl ring-4 ring-card sm:-mt-12 sm:size-24"
            />
            <div className="min-w-0 flex-1 space-y-1 pt-2">
              <div className="flex flex-wrap items-center gap-2">
                <h1 className="truncate text-2xl font-semibold tracking-tight">{server.name}</h1>
                <StateBadge state={server.state} />
              </div>
              <p className="truncate text-sm text-muted-foreground">{server.eggName}</p>
            </div>
            <Button disabled title={t("startText")} className="max-sm:w-full">
              <Power /> {t("start")}
            </Button>
          </div>
          {egg?.description && (
            <p className="line-clamp-2 max-w-3xl text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
          )}
          <dl className="flex flex-wrap gap-2">
            {facts.map(({ id, icon: Icon, label, value }) => (
              <div key={id} className="flex min-w-0 items-center gap-1.5 rounded-full border bg-muted/40 px-3 py-1 text-xs">
                {Icon && <Icon className="size-3.5 text-muted-foreground" aria-hidden="true" />}
                <dt className="text-muted-foreground">{label}</dt>
                <dd className="max-w-48 truncate font-medium" title={value}>
                  {value}
                </dd>
              </div>
            ))}
          </dl>
          <div className="border-t">
            <ServerTabs id={server.id} active={tab} />
          </div>
        </div>
      </header>
      {children}
    </div>
  );
}
