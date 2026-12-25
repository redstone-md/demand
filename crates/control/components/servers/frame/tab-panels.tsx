import { Activity, useCallback, useLayoutEffect, useMemo, useRef, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { CubeLoader } from "@/components/motion/cube-loader";
import { UnsavedContext } from "@/components/servers/frame/unsaved";
import { rowTab, type ServerTab, type TabLink } from "@/components/servers/frame/tabs";
import { useSwipe } from "@/lib/gestures/use-swipe";
import { gsap, motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

/** Tabs whose content sizes itself to the space left and scrolls inside, instead of scrolling as a whole. */
const FIXED: ReadonlySet<ServerTab> = new Set(["overview", "console", "players", "voice", "files", "properties", "settings", "game", "saves", "launcher", "backups", "packs"]);

interface TabPanelsProps {
  tabs: TabLink[];
  /** The tab of the address. */
  active: ServerTab;
  /** The tab just asked for, whose page is still on its way. */
  next: ServerTab | null;
  onUnsaved: (tab: ServerTab, unsaved: boolean) => void;
  /** Opens another tab, after a swipe. */
  onOpen: (tab: TabLink) => void;
  children: ReactNode;
}

/**
 * Keeps every tab that was opened, hidden, so filters, drafts, lists and scroll places are still there when the
 * reader comes back. An opened tab shows at once, with what it had, and its fresh data replaces that. The new tab
 * slides in from the side it lies on, and a finger can pull the neighbours in.
 */
export function TabPanels({ tabs, active, next, onUnsaved, onOpen, children }: TabPanelsProps) {
  const kept = useRef(new Map<ServerTab, ReactNode>());
  kept.current.set(active, children);
  const shown = next ?? active;
  const t = useTranslations("common");
  const body = useRef<HTMLDivElement>(null);
  const before = useRef(shown);

  const at = tabs.findIndex((tab) => tab.id === rowTab(shown));
  useSwipe(body, { has: (step) => at >= 0 && tabs[at + step] !== undefined, onSwipe: (step) => onOpen(tabs[at + step]) });

  useLayoutEffect(() => {
    if (before.current === shown || !body.current) return;
    const place = (tab: ServerTab) => tabs.findIndex((item) => item.id === rowTab(tab));
    // The catalogue of packs lies behind the tab it belongs to.
    const side = place(shown) > place(before.current) || shown === "packs" ? 1 : -1;
    before.current = shown;
    pinTabs(body.current);
    const panel = body.current.querySelector(`[data-tab="${shown}"]`);
    if (!panel || !motionAllowed()) return;
    const tween = gsap.fromTo(panel, { x: 36 * side, autoAlpha: 0 }, { x: 0, autoAlpha: 1, duration: 0.38, ease: "expo.out", clearProps: "transform,opacity,visibility" });
    return () => {
      tween.progress(1);
    };
  }, [shown, tabs]);

  return (
    <div ref={body} className="flex min-h-0 flex-1 flex-col overflow-x-clip max-md:min-h-(--below-tabs)">
      {[...kept.current].map(([tab, node]) => (
        <Activity key={tab} mode={tab === shown ? "visible" : "hidden"}>
          <Panel tab={tab} onUnsaved={onUnsaved}>
            {node}
          </Panel>
        </Activity>
      ))}
      {!kept.current.has(shown) && (
        <div data-tab={shown} className="grid flex-1 place-items-center py-16">
          <CubeLoader label={t("loading")} className="animate-in delay-200 duration-300 fill-mode-both fade-in" />
        </div>
      )}
    </div>
  );
}

function Panel({ tab, onUnsaved, children }: { tab: ServerTab; onUnsaved: TabPanelsProps["onUnsaved"]; children: ReactNode }) {
  const report = useCallback((unsaved: boolean) => onUnsaved(tab, unsaved), [onUnsaved, tab]);
  const content = useMemo(() => <UnsavedContext value={report}>{children}</UnsavedContext>, [report, children]);
  return (
    <div
      data-tab={tab}
      className={cn(
        "flex-1",
        // Below this height the page scrolls instead of squeezing the tab.
        FIXED.has(tab)
          ? "flex min-h-0 flex-col tall:min-h-[25rem]"
          : // The negative margin puts the scrollbar in the page's gutter, so it does not narrow the tab.
            "min-h-0 tall:-mr-3 tall:overflow-y-auto tall:overscroll-contain tall:pr-3 tall:pb-2 tall:[scrollbar-gutter:stable]",
      )}
    >
      {content}
    </div>
  );
}

/** On a phone, where the document scrolls, a new tab starts at its top while the row of tabs stays where it is. */
function pinTabs(body: HTMLElement) {
  const page = document.documentElement;
  const row = body.previousElementSibling;
  if (!row) return;
  const top = body.getBoundingClientRect().top + page.scrollTop - row.getBoundingClientRect().height;
  const bar = Number.parseFloat(getComputedStyle(row).top) || 0;
  const gap = Number.parseFloat(getComputedStyle(body.parentElement ?? body).rowGap) || 0;
  const pinned = top - bar - gap;
  if (page.scrollTop > pinned) page.scrollTop = pinned;
}
