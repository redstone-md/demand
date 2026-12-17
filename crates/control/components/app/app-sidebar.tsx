import { signOut, type User } from "@volt/api";
import { LogOut } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

import { SidebarCapacity } from "@/components/app/sidebar-capacity";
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
import type { NavGroup } from "@/lib/nav";

/** The active link is a filled pill in the brand colour, as in the console's bento design. */
const pill =
  "h-9 rounded-full px-3 data-[active=true]:bg-primary data-[active=true]:font-semibold data-[active=true]:text-primary-foreground";

/** Adapted from @shadcnstore/app-1: grouped domain links over the Sidebar primitive, machine memory and the user in the footer. */
export function AppSidebar({ groups, viewer }: { groups: NavGroup[]; viewer?: User }) {
  const t = useTranslations("nav");
  const pathname = usePathname();
  const { setOpenMobile } = useSidebar();
  const active = (href: string) => pathname === href || (href !== "/admin" && pathname.startsWith(`${href}/`));
  return (
    <Sidebar>
      <SidebarHeader className="h-16 justify-center px-4">
        <Brand />
      </SidebarHeader>
      <SidebarContent>
        {groups.map((group, index) => (
          <SidebarGroup key={group.label ?? index}>
            {group.label && (
              <SidebarGroupLabel className="text-xs font-semibold tracking-wider text-muted-foreground uppercase">{t(group.label)}</SidebarGroupLabel>
            )}
            <SidebarGroupContent>
              <SidebarMenu>
                {group.links.map(({ href, label, icon: Icon }) => (
                  <SidebarMenuItem key={href}>
                    <SidebarMenuButton
                      asChild
                      isActive={active(href)}
                      tooltip={t(label)}
                      className={pill}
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
        <SidebarFooter className="gap-3 p-3">
          <SidebarCapacity />
          <SidebarMenu>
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
    </Sidebar>
  );
}
