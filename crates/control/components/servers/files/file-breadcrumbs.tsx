import { ChevronRight, FolderOpen } from "lucide-react";
import { Fragment } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { folderHref } from "@/components/servers/files/paths";

/** Where the folder is, each part a link up to it. Structure after Origin UI's breadcrumb with a folder icon. */
export function FileBreadcrumbs({ serverId, path }: { serverId: string; path: string }) {
  const t = useTranslations("servers.files");
  const parts = path ? path.split("/") : [];
  const link =
    "rounded-md px-1 text-muted-foreground transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none";
  return (
    <nav aria-label={t("breadcrumb")} className="min-w-0">
      <ol className="flex flex-wrap items-center gap-1 text-sm">
        <li className="flex items-center">
          {parts.length === 0 ? (
            <span aria-current="page" className="flex items-center gap-1.5 px-1 font-medium">
              <FolderOpen className="size-4 text-muted-foreground" aria-hidden="true" />
              {t("root")}
            </span>
          ) : (
            <Link href={folderHref(serverId, "")} className={`${link} flex items-center gap-1.5`}>
              <FolderOpen className="size-4" aria-hidden="true" />
              {t("root")}
            </Link>
          )}
        </li>
        {parts.map((part, index) => {
          const last = index === parts.length - 1;
          const target = parts.slice(0, index + 1).join("/");
          return (
            <Fragment key={target}>
              <li aria-hidden="true">
                <ChevronRight className="size-3.5 text-muted-foreground/70" />
              </li>
              <li className="min-w-0">
                {last ? (
                  <span aria-current="page" className="block truncate px-1 font-medium">
                    {part}
                  </span>
                ) : (
                  <Link href={folderHref(serverId, target)} className={`${link} block truncate`}>
                    {part}
                  </Link>
                )}
              </li>
            </Fragment>
          );
        })}
      </ol>
    </nav>
  );
}
