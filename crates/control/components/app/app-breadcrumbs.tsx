import { ChevronLeft } from "lucide-react";
import { Fragment } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useData, useI18n, usePathname } from "volt-rs/navigation";

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/ui/breadcrumb";
import type { Messages } from "@/lib/i18n/messages";
import type { NavGroup, NavLink } from "@/lib/nav";

type CrumbLabel = keyof Messages["crumbs"];

/** Path words that name a page below a section. */
const WORDS: Record<string, CrumbLabel> = {
  new: "new",
  edit: "edit",
  cloud: "cloud",
  settings: "settings",
  game: "game",
  console: "console",
  players: "players",
  files: "files",
  properties: "properties",
  saves: "saves",
  launcher: "launcher",
  plugins: "plugins",
  packs: "packs",
  backups: "backups",
  limits: "limits",
};

/** What an id segment stands for, by the section it is under. */
const ITEMS: Record<string, CrumbLabel> = {
  "/servers": "server",
  "/machines": "machine",
  "/games": "gameItem",
  "/machines/limits": "limit",
  "/servers/new": "gameItem",
  "/servers/new/in": "gameItem",
  "/games/in": "gameItem",
};

interface Crumb {
  href: string;
  label: string;
  icon?: NavLink["icon"];
}

type Named = { name: string } | null | undefined;

/** What the shown page is about, by the fields the loaders use for it. */
interface PageItem {
  server?: Named;
  detail?: { server?: Named };
  machine?: Named;
  limit?: Named;
  game?: Named;
  egg?: Named;
}

function useItemName(): string | undefined {
  const data = useData<PageItem | undefined>();
  return (data?.server ?? data?.detail?.server ?? data?.machine ?? data?.limit ?? data?.game ?? data?.egg)?.name;
}

/** The current page as a trail: the sidebar section it belongs to, then the pages below it. */
export function AppBreadcrumbs({ groups }: { groups: NavGroup[] }) {
  const nav = useTranslations("nav");
  const t = useTranslations("crumbs");
  const { locales } = useI18n();
  const name = useItemName();
  const segments = usePathname().split("/").filter(Boolean);
  if (locales.includes(segments[0] ?? "")) segments.shift();
  const path = `/${segments.join("/")}`;

  const links = groups.flatMap((group) => group.links);
  const section = links
    .filter((link) => path === link.href || path.startsWith(`${link.href}/`))
    .sort((a, b) => b.href.length - a.href.length)[0];
  if (!section) return null;

  const crumbs: Crumb[] = [{ href: section.href, label: nav(section.label), icon: section.icon }];
  let href = section.href;
  for (const segment of path.slice(section.href.length).split("/").filter(Boolean)) {
    const parent = href;
    href = `${href}/${segment}`;
    // `/games/in/minecraft`: `in` is no page.
    if (segment === "in") continue;
    const word = WORDS[segment];
    const item = ITEMS[parent];
    // The tabs of a server are one page: the trail stays the same between them.
    if (word && ITEMS[parent.slice(0, parent.lastIndexOf("/"))] === "server") continue;
    if (word) crumbs.push({ href, label: t(word) });
    else if (item) crumbs.push({ href, label: name ?? t(item) });
  }

  const above = crumbs.at(-2);
  return (
    <Breadcrumb className="flex min-w-0 flex-1 items-center gap-1">
      {above && (
        <Link
          href={above.href}
          aria-label={nav("backTo", { page: above.label })}
          className="-ml-2.5 grid size-10 shrink-0 place-items-center rounded-full text-muted-foreground transition-[color,scale] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 active:scale-90 md:hidden"
        >
          <ChevronLeft className="size-5" aria-hidden="true" />
        </Link>
      )}
      <BreadcrumbList className="min-w-0 flex-nowrap">
        {crumbs.map((crumb, index) => {
          const last = index === crumbs.length - 1;
          const Icon = crumb.icon;
          const content = (
            <>
              {Icon && <Icon className="size-4" aria-hidden="true" />}
              <span className="truncate">{crumb.label}</span>
            </>
          );
          return (
            <Fragment key={crumb.href}>
              {index > 0 && <BreadcrumbSeparator className="max-sm:hidden" />}
              <BreadcrumbItem className={last ? "min-w-0" : "max-sm:hidden"}>
                {last ? (
                  <BreadcrumbPage className="flex min-w-0 items-center gap-2 font-medium">{content}</BreadcrumbPage>
                ) : (
                  <BreadcrumbLink asChild className="flex items-center gap-2">
                    <Link href={crumb.href}>{content}</Link>
                  </BreadcrumbLink>
                )}
              </BreadcrumbItem>
            </Fragment>
          );
        })}
      </BreadcrumbList>
    </Breadcrumb>
  );
}
