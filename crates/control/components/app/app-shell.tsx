import { useRef, type ReactNode } from "react";
import type { User } from "@volt/api";
import { useTranslations } from "use-intl";
import { usePathname } from "volt-rs/navigation";

import { AppBreadcrumbs } from "@/components/app/app-breadcrumbs";
import { Dock } from "@/components/app/dock";
import { NavBeam } from "@/components/app/nav-beam";
import { PullToRefresh } from "@/components/app/pull-to-refresh";
import { AppSidebar } from "@/components/app/app-sidebar";
import { LocaleSwitcher } from "@/components/site/locale-switcher";
import { Separator } from "@/components/ui/separator";
import { SidebarInset, SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { usePageReveal, useScrollMemory } from "@/lib/motion/use-page-reveal";
import { adminNav, type NavGroup } from "@/lib/nav";

interface AppShellProps {
  groups: NavGroup[];
  /** The signed-in user, from the page loader's `viewer` field. */
  viewer?: User;
  children: ReactNode;
}

/**
 * Layout of signed-in pages. On a window with room (`tall`) the sidebar and the top bar stay and the page below
 * scrolls; a page that fills the window (`Page fill`) does not scroll at all, its own panels do. On a phone the
 * document itself scrolls under a sticky top bar: with a scroller of our own iOS moves the whole frame when the
 * keyboard opens and leaves it cut off. The sidebar is a sheet there and
 * the dock at the lower edge leads to the main places.
 */
export function AppShell({ groups, viewer, children }: AppShellProps) {
  const t = useTranslations("nav");
  const pathname = usePathname();
  const scroller = useRef<HTMLDivElement>(null);
  useScrollMemory(scroller, pathname);
  usePageReveal(scroller, pathname);
  const all = viewer?.role === "admin" ? [...groups, adminNav] : groups;
  return (
    <SidebarProvider className="min-h-dvh tall:h-dvh tall:min-h-0 tall:overflow-clip">
      <AppSidebar groups={all} viewer={viewer} />
      {/* min-w-0: the inset is a flex item and would otherwise refuse to shrink below its widest child. */}
      <SidebarInset className="min-w-0 overflow-x-clip tall:h-full tall:overflow-clip">
        <header className="sticky top-0 z-20 flex h-(--bar) shrink-0 items-center gap-2 border-b bg-background/85 px-4 pt-[env(safe-area-inset-top)] backdrop-blur-xl sm:px-6">
          <SidebarTrigger aria-label={t("toggleSidebar")} className="-ml-1 max-md:hidden" />
          <Separator orientation="vertical" className="mr-1 max-md:hidden data-[orientation=vertical]:h-4" />
          <AppBreadcrumbs groups={all} />
          <div className="ml-auto flex items-center gap-1">
            <LocaleSwitcher />
          </div>
          <NavBeam />
        </header>
        <div ref={scroller} data-scroller className="relative flex-1 tall:min-h-0 tall:overflow-x-hidden tall:overflow-y-auto tall:overscroll-contain tall:[scrollbar-gutter:stable]">
          {/* A container: the sidebar takes 256 px, so blocks inside size themselves by this width (`@4xl:`), not the viewport. */}
          <div className="mx-auto w-full max-w-7xl px-4 pt-4 pb-5 max-md:pb-[calc(var(--dock)+1rem)] sm:px-6 md:pt-5 has-[[data-fill]]:max-w-[110rem] tall:has-[[data-fill]]:h-full tall:has-[[data-fill]]:pb-4">
            <PullToRefresh>
              <div className="@container h-full">{children}</div>
            </PullToRefresh>
          </div>
        </div>
      </SidebarInset>
      <Dock />
    </SidebarProvider>
  );
}
