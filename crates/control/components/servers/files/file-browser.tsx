import {
  deleteFile,
  makeFolder,
  readFile,
  renameFile,
  type FileItem,
  type FolderView,
} from "@volt/api";
import { FolderPlus, FolderX, Upload } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useAction } from "volt-rs/actions";
import { useRouter } from "volt-rs/navigation";

import { formatBytes } from "@/components/machines/format";
import { FileBreadcrumbs } from "@/components/servers/files/file-breadcrumbs";
import { DeleteDialog, NameDialog } from "@/components/servers/files/file-dialogs";
import { FileEditor } from "@/components/servers/files/file-editor";
import { FileTable } from "@/components/servers/files/file-table";
import { joinPath } from "@/components/servers/files/paths";
import { useFileUpload } from "@/components/servers/files/use-server-upload";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

interface FileBrowserProps {
  serverId: string;
  folder: FolderView;
  maxText: number;
  maxUpload: number;
  maxPart: number;
}

/** The server's files: one folder at a time, with upload, new folder, rename, delete and a text editor. */
export function FileBrowser({ serverId, folder, maxText, maxUpload, maxPart }: FileBrowserProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("servers.files");
  const serverText = useServerText();
  const [opened, setOpened] = useState<{ path: string; content: string } | null>(null);
  const [notice, setNotice] = useState<string>();
  const [creating, setCreating] = useState(false);
  const [renaming, setRenaming] = useState<FileItem | null>(null);
  const [deleting, setDeleting] = useState<FileItem | null>(null);
  const picker = useRef<HTMLInputElement>(null);
  const read = useAction(readFile);
  const upload = useFileUpload(serverId, maxPart);
  const [sending, setSending] = useState<File | null>(null);
  const { refresh } = useRouter();
  const create = useAction(makeFolder, { refresh: true });
  const rename = useAction(renameFile, { refresh: true });
  const remove = useAction(deleteFile, { refresh: true });

  // Only another folder closes the file; the tab coming back into sight runs this again and must not.
  const shownFolder = useRef(folder.path);
  useEffect(() => {
    if (shownFolder.current === folder.path) return;
    shownFolder.current = folder.path;
    setOpened(null);
    setNotice(undefined);
  }, [folder.path]);

  const open = async (entry: FileItem) => {
    if (entry.size > maxText) {
      setNotice(t("tooLarge", { name: entry.name, limit: formatBytes(maxText, 0) }));
      return;
    }
    setNotice(undefined);
    try {
      const file = await read.run({ id: serverId, path: joinPath(folder.path, entry.name) });
      setOpened(file);
    } catch (error) {
      setNotice(actionMessage(error));
    }
  };

  const send = async (file: File | undefined) => {
    if (picker.current) picker.current.value = "";
    if (!file) return;
    if (file.size > maxUpload) {
      setNotice(t("uploadTooLarge", { name: file.name, limit: formatBytes(maxUpload, 0) }));
      return;
    }
    setNotice(undefined);
    setSending(file);
    try {
      await upload.sendTo(folder.path, file);
      refresh();
    } catch (error) {
      setNotice(actionMessage(error));
    } finally {
      setSending(null);
    }
  };

  const succeeded = (promise: Promise<unknown>) =>
    promise.then(
      () => true,
      () => false,
    );

  const unavailable = folder.error !== undefined && folder.error !== null;
  return (
    <div className={cn("grid min-h-0 flex-1 gap-3.5", opened && "@4xl:grid-cols-[20rem_minmax(0,1fr)]")}>
      <section
        aria-label={t("label")}
        // An open file takes the list's place on a narrow page and stands beside it on a wide one.
        className={cn("@container flex min-h-0 min-w-0 flex-col overflow-hidden rounded-2xl border bg-card", opened && "@max-4xl:hidden")}
      >
        <header className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-3">
          <FileBreadcrumbs serverId={serverId} path={folder.path} />
          <div className="flex flex-wrap gap-2">
            <Button size="sm" variant="outline" disabled={unavailable} onClick={() => setCreating(true)}>
              <FolderPlus /> {t("newFolder")}
            </Button>
            <Button size="sm" disabled={unavailable || sending !== null} onClick={() => picker.current?.click()}>
              <Upload /> {sending ? t("uploading", { percent: sending.size > 0 ? (upload.sent ?? sending.size) / sending.size : 1 }) : t("upload")}
            </Button>
            <input
              ref={picker}
              type="file"
              name="file"
              className="hidden"
              tabIndex={-1}
              aria-hidden="true"
              onChange={(event) => void send(event.target.files?.[0])}
            />
          </div>
        </header>
        {(notice || read.pending) && (
          <p role="status" className={`border-b px-4 py-2 text-sm ${notice ? "text-danger" : "text-muted-foreground"}`}>
            {notice ?? t("loading")}
          </p>
        )}
        {unavailable ? (
          <Empty className="py-12">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <FolderX />
              </EmptyMedia>
              <EmptyTitle>{t("unavailable")}</EmptyTitle>
              <EmptyDescription>{serverText(folder.error ?? "")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : folder.entries.length === 0 ? (
          <Empty className="py-12">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <FolderPlus />
              </EmptyMedia>
              <EmptyTitle>{t("empty")}</EmptyTitle>
              <EmptyDescription>{t("emptyText")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
          <FileTable
            serverId={serverId}
            folder={folder.path}
            entries={folder.entries}
            onOpen={open}
            onRename={setRenaming}
            onDelete={setDeleting}
          />
          </div>
        )}
        {folder.truncated && <p className="border-t px-4 py-2 text-sm text-muted-foreground">{t("truncated")}</p>}
        <p className="border-t px-4 py-3 text-xs text-muted-foreground">
          {t("hint", { text: formatBytes(maxText, 0), upload: formatBytes(maxUpload, 0) })}
        </p>
      </section>
      {opened && (
        <FileEditor key={opened.path} serverId={serverId} path={opened.path} content={opened.content} onClose={() => setOpened(null)} />
      )}
      <NameDialog
        open={creating}
        title={t("newFolder")}
        label={t("folderName")}
        initial=""
        submit={t("create")}
        pending={create.pending}
        error={actionMessage(create.error, "name")}
        onClose={() => setCreating(false)}
        onSubmit={(name) => succeeded(create.run({ id: serverId, folder: folder.path, name }))}
      />
      <NameDialog
        open={renaming !== null}
        title={t("renameTitle", { name: renaming?.name ?? "" })}
        label={t("newName")}
        initial={renaming?.name ?? ""}
        submit={t("rename")}
        pending={rename.pending}
        error={actionMessage(rename.error, "to")}
        onClose={() => setRenaming(null)}
        onSubmit={(to) => succeeded(rename.run({ id: serverId, folder: folder.path, name: renaming?.name ?? "", to }))}
      />
      <DeleteDialog
        name={deleting?.name ?? null}
        folder={deleting?.kind === "folder"}
        pending={remove.pending}
        error={actionMessage(remove.error)}
        onClose={() => setDeleting(null)}
        onConfirm={() => succeeded(remove.run({ id: serverId, path: joinPath(folder.path, deleting?.name ?? "") }))}
      />
    </div>
  );
}
