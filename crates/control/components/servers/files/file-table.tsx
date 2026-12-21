import type { FileItem } from "@volt/api";
import { File, FileSymlink, FileText, Folder, MoreHorizontal, Pencil, Trash2 } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { formatBytes, formatMoment } from "@/components/machines/format";
import { folderHref, joinPath } from "@/components/servers/files/paths";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

/** Endings of files the editor is most likely to be used for, shown with a text icon. */
const TEXT = /\.(txt|properties|ya?ml|json|toml|ini|cfg|conf|log|md|xml|sh|csv|lua|js)$/i;

interface FileTableProps {
  serverId: string;
  folder: string;
  entries: FileItem[];
  onOpen: (entry: FileItem) => void;
  onRename: (entry: FileItem) => void;
  onDelete: (entry: FileItem) => void;
}

/** A folder's entries with size and last change. Structure after reui's file manager table. */
export function FileTable({ serverId, folder, entries, onOpen, onRename, onDelete }: FileTableProps) {
  const t = useTranslations("servers.files");
  const locale = useLocale();
  return (
    <Table>
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead className="pl-4">{t("name")}</TableHead>
          <TableHead className="w-20 text-right @xl:w-28">{t("size")}</TableHead>
          <TableHead className="hidden w-56 @3xl:table-cell">{t("modified")}</TableHead>
          <TableHead className="w-12 pr-4">
            <span className="sr-only">{t("actions", { name: "" })}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {entries.map((entry) => {
          const path = joinPath(folder, entry.name);
          const Icon =
            entry.kind === "folder"
              ? Folder
              : entry.kind === "link"
                ? FileSymlink
                : TEXT.test(entry.name)
                  ? FileText
                  : File;
          const name =
            "flex min-w-0 items-center gap-2.5 rounded-md text-left font-medium focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none";
          const label = (
            <>
              <Icon
                className={entry.kind === "folder" ? "size-4 shrink-0 text-primary" : "size-4 shrink-0 text-muted-foreground"}
                aria-hidden="true"
              />
              <span className="truncate">{entry.name}</span>
            </>
          );
          return (
            <TableRow key={entry.name}>
              <TableCell className="max-w-0 pl-4">
                {entry.kind === "folder" ? (
                  <Link href={folderHref(serverId, path)} className={`${name} hover:text-primary`}>
                    {label}
                  </Link>
                ) : entry.kind === "file" ? (
                  <button type="button" onClick={() => onOpen(entry)} className={`${name} w-full hover:text-primary`}>
                    {label}
                  </button>
                ) : (
                  <span className={`${name} text-muted-foreground`}>
                    {label}
                    {entry.kind === "link" && <span className="text-xs font-normal">· {t("link")}</span>}
                  </span>
                )}
              </TableCell>
              <TableCell className="text-right text-muted-foreground tabular-nums">
                {entry.kind === "file" ? formatBytes(entry.size) : "—"}
              </TableCell>
              <TableCell className="hidden text-muted-foreground tabular-nums @3xl:table-cell">
                {entry.modified ? formatMoment(entry.modified, locale) : "—"}
              </TableCell>
              <TableCell className="pr-4 text-right">
                <DropdownMenu>
                  <DropdownMenuTrigger asChild>
                    <Button variant="ghost" size="icon" className="size-8" aria-label={t("actions", { name: entry.name })}>
                      <MoreHorizontal />
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="end">
                    {entry.kind === "file" && (
                      <DropdownMenuItem onSelect={() => onOpen(entry)}>
                        <FileText /> {t("open")}
                      </DropdownMenuItem>
                    )}
                    <DropdownMenuItem onSelect={() => onRename(entry)}>
                      <Pencil /> {t("rename")}
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant="destructive" onSelect={() => onDelete(entry)}>
                      <Trash2 /> {t("delete")}
                    </DropdownMenuItem>
                  </DropdownMenuContent>
                </DropdownMenu>
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}
