import type { ReactNode } from "react";
import type { User } from "@volt/api";
import { useTranslations } from "use-intl";

import { AppBreadcrumbs } from "@/components/app/app-breadcrumbs";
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
        {/* Opaque, with a rule: a translucent bar let the banners scroll through it as a coloured smear. */}
        <header className="sticky top-0 z-20 flex h-16 shrink-0 items-center gap-2 border-b bg-background px-4 sm:px-6">
          <SidebarTrigger aria-label={t("toggleSidebar")} className="-ml-1" />
          <Separator orientation="vertical" className="mr-1 data-[orientation=vertical]:h-4" />
          <AppBreadcrumbs groups={all} />
          <div className="ml-auto flex items-center gap-1">
            <LocaleSwitcher />
          </div>
        </header>
        {/* A container: the sidebar takes 256 px, so blocks inside size themselves by this width (`@4xl:`), not the viewport. */}
        <div className="mx-auto w-full max-w-7xl px-4 py-6 sm:px-6">
          <div className="@container">{children}</div>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
