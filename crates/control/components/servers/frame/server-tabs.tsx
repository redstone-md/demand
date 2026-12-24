import type { ContentKind } from "@volt/api";
import { useEffect, useRef } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import type { ServerTab, TabLink } from "@/components/servers/frame/tabs";
import { useGlide } from "@/lib/motion/use-glide";
import { cn } from "@/lib/utils";

interface ServerTabsProps {
  tabs: TabLink[];
  active: ServerTab;
  content?: ContentKind | null;
  /** Tabs with changes that are not saved yet. */
  unsaved: ReadonlySet<ServerTab>;
  hrefOf: (tab: TabLink) => string;
  onOpen: (tab: ServerTab) => void;
}

/**
 * The sections of a server as links, so each has its own address and works without JavaScript. On a phone the row
 * sticks below the top bar. The extensions tab is called Mods on mod loaders.
 */
export function ServerTabs({ tabs, active, content, unsaved, hrefOf, onOpen }: ServerTabsProps) {
  const t = useTranslations("servers.tabs");
  const row = useRef<HTMLElement>(null);
  const placed = useRef(false);
  const marker = useGlide(row, "server", active);
  // The row scrolls sideways where the tabs do not fit: bring the open one into view without moving the page.
  useEffect(() => {
    const nav = row.current;
    const open = nav?.querySelector<HTMLElement>("[aria-current=page]");
    if (!nav || !open) return;
    const left = open.offsetLeft - (nav.clientWidth - open.offsetWidth) / 2;
    nav.scrollTo({ left, behavior: placed.current ? "smooth" : "instant" });
    placed.current = true;
  }, [active]);
  return (
    <nav
      ref={row}
      aria-label={t("label")}
      className="relative flex shrink-0 gap-0.5 overflow-x-auto rounded-2xl border bg-card/90 p-1.5 backdrop-blur-xl [scrollbar-width:none] max-md:sticky max-md:top-[calc(var(--bar)+0.5rem)] max-md:z-10"
    >
      <span ref={marker} aria-hidden="true" className="invisible absolute top-0 left-0 rounded-xl bg-accent" />
      {tabs.map((tab) => {
        const { id, icon: Icon } = tab;
        return (
          <Link
            key={id}
            href={hrefOf(tab)}
            scroll={false}
            onNavigate={() => onOpen(id)}
            aria-current={id === active ? "page" : undefined}
            className={cn(
              "relative flex shrink-0 items-center gap-2 rounded-xl px-2.5 py-2 text-sm font-medium transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none md:py-1.5",
              id === active ? "text-foreground [&_svg]:text-link" : "text-muted-foreground hover:text-foreground",
            )}
          >
            <Icon className="size-4" aria-hidden="true" />
            {id === "plugins" && content === "mods" ? t("mods") : t(id)}
            {unsaved.has(id) && <span role="img" aria-label={t("unsaved")} className="size-1.5 rounded-full bg-warning" />}
          </Link>
        );
      })}
    </nav>
  );
}
