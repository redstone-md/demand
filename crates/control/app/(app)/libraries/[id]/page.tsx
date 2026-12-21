import type { PageProps } from "@volt/api";
import { Boxes, Cpu, Gauge, SlidersHorizontal } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { Page } from "@/components/app/page";
import { LibraryServerRow } from "@/components/libraries/library-server-row";
import { PlacesBar } from "@/components/libraries/places-bar";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { OwnerBadge } from "@/components/team/owner-badge";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Library" };

/** How often the page reloads while a server starts, stops or waits for another one. */
const BUSY_REFRESH_SECONDS = 2;

/** One library: its places, its machine and its servers, each with what a start of it would do. */
export default function LibraryPage({ data }: PageProps<"/libraries/[id]">) {
  const t = useTranslations("libraries");
  const { library } = data;
  const busy = library.servers.some(
    ({ server, swap }) => isTransitional(runLabel(server)) || (swap && swap.stage !== "failed"),
  );
  useAutoRefresh(busy ? BUSY_REFRESH_SECONDS : HEARTBEAT_SECONDS);
  const count = library.servers.length + library.hidden;
  const actions = (
    <>
      <OwnerBadge owner={library.owner} />
      {library.manage && (
        <Button asChild variant="outline">
          <Link href={`/libraries/${library.id}/settings`}>
            <SlidersHorizontal /> {t("settings")}
          </Link>
        </Button>
      )}
    </>
  );
  return (
    <Page title={library.name} actions={actions}>
      <div className="grid items-start gap-3.5 @4xl:grid-cols-3">
        <BentoTile title={t("form.maxRunning")} icon={Gauge} tone="hero">
          <PlacesBar running={library.running} max={library.maxRunning} />
          <p className="flex min-w-0 items-center gap-2 text-sm text-muted-foreground">
            <Cpu className="size-4 shrink-0" aria-hidden="true" />
            <span className="min-w-0 truncate">
              {library.machine
                ? t(library.machine.online ? "onMachine" : "machineOffline", { machine: library.machine.name })
                : t("anyMachine")}
            </span>
          </p>
        </BentoTile>
        <BentoTile title={t("servers", { count })} icon={Boxes} className="@4xl:col-span-2">
          {library.servers.length > 0 ? (
            <ul className="divide-y">
              {library.servers.map((entry) => (
                <LibraryServerRow key={entry.server.id} entry={entry} />
              ))}
            </ul>
          ) : (
            count === 0 && <TileEmpty>{t("noServers")}</TileEmpty>
          )}
          {library.hidden > 0 && <TileEmpty>{t("hidden", { count: library.hidden })}</TileEmpty>}
        </BentoTile>
      </div>
    </Page>
  );
}
