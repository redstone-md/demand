import type { ReactNode } from "react";
import type { User } from "@volt/api";
import { useTranslations } from "use-intl";

import { AppSidebar } from "@/components/app/app-sidebar";
import { LocaleSwitcher } from "@/components/site/locale-switcher";
import { Separator } from "@/components/ui/separator";
import { SidebarInset, SidebarProvider, SidebarTrigger } from "@/components/ui/sidebar";
import { adminNav, type NavGroup } from "@/lib/nav";

interface AppShellProps {
  groups: NavGroup[];
  /** The signed-in user, from the page loader's `viewer` field. */
  viewer?: User;
  children: ReactNode;
}

/** Layout of signed-in pages: the sidebar collapses into a sheet on small screens. */
export function AppShell({ groups, viewer, children }: AppShellProps) {
  const t = useTranslations("nav");
  const all = viewer?.role === "admin" && !groups.includes(adminNav) ? [...groups, adminNav] : groups;
  return (
    <SidebarProvider>
      <AppSidebar groups={all} viewer={viewer} />
      {/* min-w-0: the inset is a flex item and would otherwise refuse to shrink below its widest child. */}
      <SidebarInset className="min-w-0">
        <header className="sticky top-0 z-10 flex h-16 items-center gap-2 border-b bg-background/80 px-4 backdrop-blur sm:px-6">
          <SidebarTrigger aria-label={t("toggleSidebar")} />
          <Separator orientation="vertical" className="mx-1 data-[orientation=vertical]:h-5" />
          <div className="ml-auto">
            <LocaleSwitcher />
          </div>
        </header>
        <div className="mx-auto w-full max-w-5xl px-4 py-8 sm:px-6">{children}</div>
      </SidebarInset>
    </SidebarProvider>
  );
}
