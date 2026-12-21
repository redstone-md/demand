import { useRef, type ReactNode } from "react";
import type { User } from "@volt/api";
import { useTranslations } from "use-intl";
import { usePathname } from "volt-rs/navigation";

import { AppBreadcrumbs } from "@/components/app/app-breadcrumbs";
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
 * Layout of signed-in pages. The window itself never scrolls: the sidebar and the top bar stay, and the page below
 * scrolls. A page that fills the window (`Page fill`) does not scroll at all; its own panels do. On a window too
 * low for that, such as a phone on its side, every page scrolls. The sidebar is a sheet on small screens.
 */
export function AppShell({ groups, viewer, children }: AppShellProps) {
  const t = useTranslations("nav");
  const pathname = usePathname();
  const scroller = useRef<HTMLDivElement>(null);
  useScrollMemory(scroller, pathname);
  usePageReveal(scroller, pathname);
  const all = viewer?.role === "admin" && !groups.includes(adminNav) ? [...groups, adminNav] : groups;
  return (
    <SidebarProvider className="h-dvh min-h-0 overflow-hidden">
      <AppSidebar groups={all} viewer={viewer} />
      {/* min-w-0: the inset is a flex item and would otherwise refuse to shrink below its widest child. */}
      <SidebarInset className="h-full min-w-0 overflow-hidden">
        <header className="z-20 flex h-14 shrink-0 items-center gap-2 border-b bg-background px-4 sm:px-6">
          <SidebarTrigger aria-label={t("toggleSidebar")} className="-ml-1" />
          <Separator orientation="vertical" className="mr-1 data-[orientation=vertical]:h-4" />
          <AppBreadcrumbs groups={all} />
          <div className="ml-auto flex items-center gap-1">
            <LocaleSwitcher />
          </div>
        </header>
        <div ref={scroller} data-scroller className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto overscroll-contain [scrollbar-gutter:stable]">
          {/* A container: the sidebar takes 256 px, so blocks inside size themselves by this width (`@4xl:`), not the viewport. */}
          <div className="mx-auto w-full max-w-7xl px-4 py-5 sm:px-6 has-[[data-fill]]:max-w-[110rem] tall:has-[[data-fill]]:h-full tall:has-[[data-fill]]:pb-4">
            <div className="@container h-full">{children}</div>
          </div>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
