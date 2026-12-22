import { Boxes, Gamepad2, LayoutDashboard, Menu, Plus } from "lucide-react";
import { useRef, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

import { useSidebar } from "@/components/ui/sidebar";
import { useGlide } from "@/lib/motion/use-glide";
import { cn } from "@/lib/utils";

const item =
  "relative flex h-full flex-col items-center justify-center gap-1 rounded-xl text-[0.6875rem] font-medium text-muted-foreground transition-[color,scale] outline-none active:scale-90 focus-visible:text-foreground focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50 aria-[current=page]:text-link motion-reduce:transition-none";

/** The main places of the app under the thumb, on a phone only. The rest is in the menu. */
export function Dock() {
  const t = useTranslations("nav");
  const pathname = usePathname();
  const { setOpenMobile, openMobile } = useSidebar();
  const list = useRef<HTMLElement>(null);
  const at = (href: string) => pathname === href || pathname.startsWith(`${href}/`);
  const creating = at("/servers/new");
  const open = creating ? "" : (["/dashboard", "/servers", "/games"].find(at) ?? "");
  const marker = useGlide(list, "dock", open);
  const place = (href: string, label: string, icon: ReactNode) => (
    <Link href={href} aria-current={open === href ? "page" : undefined} className={item}>
      {icon} {label}
    </Link>
  );
  return (
    <nav
      ref={list}
      aria-label={t("dock")}
      className="fixed inset-x-0 bottom-0 z-30 grid h-(--dock) grid-cols-5 border-t bg-background/85 px-2 pb-[env(safe-area-inset-bottom)] backdrop-blur-xl md:hidden [&_svg]:size-5"
    >
      <span ref={marker} aria-hidden="true" className="invisible absolute top-0 left-0 grid justify-items-center">
        <span className="h-0.5 w-8 rounded-full bg-link shadow-[0_0_10px_var(--link)]" />
      </span>
      {place("/dashboard", t("overview"), <LayoutDashboard aria-hidden="true" />)}
      {place("/servers", t("servers"), <Boxes aria-hidden="true" />)}
      <Link href="/servers/new" aria-label={t("newServer")} aria-current={creating ? "page" : undefined} className="group grid place-items-center outline-none">
        <span className="grid size-11 place-items-center rounded-2xl bg-primary text-primary-foreground shadow-[0_4px_18px_-4px_var(--link)] transition-transform group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50 group-active:scale-90 motion-reduce:transition-none">
          <Plus aria-hidden="true" />
        </span>
      </Link>
      {place("/games", t("games"), <Gamepad2 aria-hidden="true" />)}
      <button type="button" aria-expanded={openMobile} onClick={() => setOpenMobile(true)} className={cn(item)}>
        <Menu aria-hidden="true" /> {t("menu")}
      </button>
    </nav>
  );
}
