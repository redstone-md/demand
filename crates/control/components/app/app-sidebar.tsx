import { signOut, type User } from "@volt/api";
import { Download, LogOut } from "lucide-react";
import { useRef } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

import { UserAvatar } from "@/components/app/user-avatar";
import { Brand } from "@/components/site/brand";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar";
import { install, useInstall } from "@/lib/pwa/install";
import { useGlide } from "@/lib/motion/use-glide";
import type { NavGroup } from "@/lib/nav";

/** The link's text sits above one pill in the brand colour, which glides to the open section. */
const link =
  "relative z-10 h-9 rounded-full px-3 transition-colors data-[active=true]:bg-transparent data-[active=true]:font-semibold data-[active=true]:text-primary-foreground data-[active=true]:hover:bg-transparent data-[active=true]:hover:text-primary-foreground";

interface AppSidebarProps {
  groups: NavGroup[];
  viewer?: User;
}

/** Adapted from @shadcnstore/app-1: grouped domain links over the Sidebar primitive, the user in the footer. */
export function AppSidebar(props: AppSidebarProps) {
  return (
    <Sidebar>
      <Menu {...props} />
    </Sidebar>
  );
}

/** Its own component: on a phone it mounts only when the drawer opens, and the pill is placed then. */
function Menu({ groups, viewer }: AppSidebarProps) {
  const t = useTranslations("nav");
  const installable = useInstall() === "ready";
  const pathname = usePathname();
  const { setOpenMobile } = useSidebar();
  const active = (href: string) => pathname === href || (href !== "/admin" && pathname.startsWith(`${href}/`));
  const list = useRef<HTMLDivElement>(null);
  const pill = useGlide(list, "sidebar", groups.flatMap((group) => group.links).find((link) => active(link.href))?.href ?? "");
  return (
    <>
      <SidebarHeader className="h-14 justify-center px-4 max-md:hidden">
        <Brand />
      </SidebarHeader>
      <SidebarContent ref={list} className="relative gap-1">
        <span ref={pill} aria-hidden="true" className="invisible absolute top-0 left-0 rounded-full bg-primary" />
        {groups.map((group, index) => (
          <SidebarGroup key={group.label ?? index} className="py-1.5">
            {group.label && (
              <SidebarGroupLabel className="text-xs font-semibold tracking-wider text-muted-foreground uppercase">{t(group.label)}</SidebarGroupLabel>
            )}
            <SidebarGroupContent>
              <SidebarMenu className="max-md:grid max-md:grid-cols-2">
                {group.links.map(({ href, label, icon: Icon }) => (
                  <SidebarMenuItem key={href}>
                    <SidebarMenuButton
                      asChild
                      isActive={active(href)}
                      tooltip={t(label)}
                      className={link}
                    >
                      <Link
                        href={href}
                        aria-current={active(href) ? "page" : undefined}
                        onClick={() => setOpenMobile(false)}
                      >
                        {Icon && <Icon />}
                        <span>{t(label)}</span>
                      </Link>
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        ))}
      </SidebarContent>
      {viewer && (
        <SidebarFooter className="gap-3 p-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))]">
          <SidebarMenu>
            {installable && (
              <SidebarMenuItem>
                <SidebarMenuButton onClick={install} className="h-9 rounded-full px-3 text-link">
                  <Download />
                  <span>{t("install")}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
            )}
            <SidebarMenuItem>
              <SidebarMenuButton asChild size="lg">
                <Link href="/settings" onClick={() => setOpenMobile(false)}>
                  <UserAvatar user={viewer} />
                  <span className="min-w-0 flex-1 text-left">
                    <span className="block truncate font-medium">{viewer.name}</span>
                    <span className="block truncate text-xs opacity-70">{viewer.email}</span>
                  </span>
                </Link>
              </SidebarMenuButton>
              <Form action={signOut}>
                <SidebarMenuAction type="submit" aria-label={t("signOut")} className="top-3">
                  <LogOut />
                </SidebarMenuAction>
              </Form>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarFooter>
      )}
    </>
  );
}
