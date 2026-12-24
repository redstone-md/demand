import {
  Bell,
  Boxes,
  Cloud,
  Cpu,
  Gamepad2,
  Gauge,
  Globe,
  HardDrive,
  LayoutDashboard,
  Settings,
  Users,
  UsersRound,
  type LucideIcon,
} from "lucide-react";

import type { Messages } from "@/lib/i18n/messages";

/** A key of the `nav` catalogue namespace; links carry keys, components translate them. */
export type NavLabel = keyof Messages["nav"];

export interface NavLink {
  href: string;
  label: NavLabel;
  icon?: LucideIcon;
}

export interface NavGroup {
  label?: NavLabel;
  links: NavLink[];
}

/** Links in the public header and footer. */
export const siteLinks: NavLink[] = [
  { href: "/#features", label: "features" },
  { href: "/#how-it-works", label: "howItWorks" },
];

/** Sidebar of signed-in pages, grouped by domain. */
export const appNav: NavGroup[] = [
  { links: [{ href: "/dashboard", label: "overview", icon: LayoutDashboard }] },
  {
    label: "hosting",
    links: [
      { href: "/servers", label: "servers", icon: Boxes },
      { href: "/games", label: "games", icon: Gamepad2 },
    ],
  },
  {
    label: "infrastructure",
    links: [
      { href: "/machines", label: "machines", icon: Cpu },
      { href: "/clouds", label: "clouds", icon: Cloud },
      { href: "/storage", label: "storage", icon: HardDrive },
      { href: "/domains", label: "domains", icon: Globe },
    ],
  },
  {
    label: "account",
    links: [
      { href: "/team", label: "team", icon: UsersRound },
      { href: "/notifications", label: "notifications", icon: Bell },
      { href: "/settings", label: "settings", icon: Settings },
    ],
  },
];

/** Sidebar group of the admin area, shown to admins only. */
export const adminNav: NavGroup = {
  label: "admin",
  links: [
    { href: "/admin", label: "overview", icon: Gauge },
    { href: "/admin/users", label: "users", icon: Users },
  ],
};
