import type { ServerView } from "@volt/api";
import { ArrowRight } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { ServerCard } from "@/components/servers/server-card";

const SHOWN = 3;

/** Running servers first, then busy and failed ones, then the rest in their given order. */
export function rank(server: ServerView): number {
  const label = runLabel(server);
  if (label === "online") return 0;
  return isTransitional(label) || label === "failed" ? 1 : 2;
}

/** The servers that matter now, as the cards of the Servers page. */
export function ServersShelf({ servers, total }: { servers: ServerView[]; total: number }) {
  const t = useTranslations("dashboard.servers");
  const shown = [...servers].sort((a, b) => rank(a) - rank(b)).slice(0, SHOWN);
  return (
    <section aria-label={t("title")} className="grid gap-3">
      {total > shown.length && (
        <Link href="/servers" className="flex items-center gap-1.5 justify-self-end text-sm text-link underline-offset-4 hover:underline">
          {t("action")} <ArrowRight className="size-4" aria-hidden="true" />
        </Link>
      )}
      <ul data-reveal-group className="grid gap-4 @xl:grid-cols-2 @4xl:grid-cols-3">
        {shown.map((server) => (
          <ServerCard key={server.id} server={server} />
        ))}
      </ul>
    </section>
  );
}
