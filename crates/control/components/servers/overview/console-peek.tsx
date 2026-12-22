import type { ServerView } from "@volt/api";
import { ArrowUpRight, Terminal } from "lucide-react";
import { useSyncExternalStore } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ConsoleRow } from "@/components/servers/console/console-row";
import { useConsoleFeed } from "@/components/servers/console/use-console-feed";
import { useDescribe } from "@/components/servers/console/use-describe";

/** Enough to fill the tallest window; the ones that do not fit are cut off at the top. */
const LINES = 60;

/** The end of the console, live, on the overview; the whole panel opens the console. */
export function ConsolePeek({ server }: { server: ServerView }) {
  const t = useTranslations("servers.console");
  const { buffer, online } = useConsoleFeed(server.id, server.run);
  useSyncExternalStore(buffer.subscribe, buffer.getVersion, buffer.getVersion);
  const describe = useDescribe();
  const lines = buffer.entries.slice(-LINES);
  return (
    <section
      data-reveal
      aria-label={t("label")}
      className="group relative flex min-h-64 min-w-0 flex-col overflow-hidden rounded-2xl border bg-console text-console-foreground transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/50 @max-4xl:hidden tall:min-h-0"
    >
      <header className="flex items-center gap-2 border-b px-4 py-3">
        <Terminal className="size-4 text-muted-foreground" aria-hidden="true" />
        <h2 className="text-sm font-semibold">
          <Link href={`/servers/${server.id}/console`} className="outline-none after:absolute after:inset-0">
            {t("title")}
          </Link>
        </h2>
        <ArrowUpRight
          className="ml-auto size-4 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5 group-hover:text-foreground motion-reduce:transition-none"
          aria-hidden="true"
        />
      </header>
      {lines.length > 0 ? (
        <div aria-hidden="true" className="relative min-h-0 flex-1 overflow-hidden">
          <div className="absolute inset-x-0 bottom-0 py-3 font-mono text-xs leading-5">
            {lines.map((entry) => (
              <ConsoleRow key={entry.key} entry={entry} sentence={describe(entry)} />
            ))}
          </div>
          <div className="absolute inset-x-0 top-0 h-16 bg-linear-to-b from-console to-transparent" />
        </div>
      ) : (
        <p className="grid flex-1 place-items-center px-6 text-center text-sm text-muted-foreground">
          {!server.machineId ? t(server.autoPlaced ? "placedAtStart" : "noMachine") : online ? t("empty") : t("offline")}
        </p>
      )}
    </section>
  );
}
