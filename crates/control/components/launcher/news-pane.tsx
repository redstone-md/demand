import { deleteLauncherPost, publishLauncherPost, type Post } from "@volt/api";
import { Newspaper, Pencil, Plus, Trash2 } from "lucide-react";
import { useEffect, useId, useState, type FormEvent } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { plain } from "@/components/launcher/preview";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { useNotify } from "@/components/servers/plugins/toasts";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** What the owner tells players in the launcher. */
export function NewsPane({ news, onNews }: { news: Post[]; onNews: (news: Post[]) => void }) {
  const t = useTranslations("launcher.studio.news");
  const format = useFormatter();
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [editing, setEditing] = useState<Post | "new">();
  const [removing, setRemoving] = useState<Post>();
  const [pending, setPending] = useState(false);
  const remove = async (post: Post) => {
    setPending(true);
    try {
      onNews(await deleteLauncherPost({ id: post.id }));
      setRemoving(undefined);
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    } finally {
      setPending(false);
    }
  };
  return (
    <div className="grid gap-4">
      <div className="flex items-start justify-between gap-3">
        <p className="text-sm text-muted-foreground">{t("text")}</p>
        <Button type="button" size="sm" className="shrink-0" onClick={() => setEditing("new")}>
          <Plus /> {t("add")}
        </Button>
      </div>
      {news.length === 0 ? (
        <div className="grid justify-items-center gap-2 rounded-xl border border-dashed p-8 text-center">
          <Newspaper className="size-7 text-muted-foreground" aria-hidden="true" />
          <p className="font-medium">{t("none")}</p>
        </div>
      ) : (
        <ul className="grid gap-2">
          {news.map((post) => (
            <li key={post.id} className="flex min-w-0 items-start gap-2 rounded-xl border bg-background/40 p-3 pl-4">
              <div className="min-w-0 flex-1 py-1">
                <p className="truncate font-medium">{post.title}</p>
                <p className="line-clamp-2 text-sm break-words text-muted-foreground">{plain(post.body)}</p>
                <p className="mt-1 text-xs text-muted-foreground">{format.dateTime(new Date(post.publishedAt * 1000), { day: "numeric", month: "long", timeZone: "UTC" })}</p>
              </div>
              <Button type="button" size="icon" variant="ghost" aria-label={t("edit", { title: post.title })} onClick={() => setEditing(post)}>
                <Pencil />
              </Button>
              <Button type="button" size="icon" variant="ghost" aria-label={t("delete", { title: post.title })} onClick={() => setRemoving(post)}>
                <Trash2 />
              </Button>
            </li>
          ))}
        </ul>
      )}
      <PostDialog post={editing} onClose={() => setEditing(undefined)} onNews={onNews} />
      <ConfirmDialog
        open={removing !== undefined}
        title={t("removeTitle")}
        text={removing?.title ?? ""}
        confirm={t("remove")}
        cancel={t("cancel")}
        pending={pending}
        destructive
        onClose={() => setRemoving(undefined)}
        onConfirm={() => removing && void remove(removing)}
      />
    </div>
  );
}

function PostDialog({ post, onClose, onNews }: { post?: Post | "new"; onClose: () => void; onNews: (news: Post[]) => void }) {
  const t = useTranslations("launcher.studio.news");
  const id = useId();
  const actionMessage = useActionMessage();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [pending, setPending] = useState(false);
  const [failure, setFailure] = useState<unknown>();
  useEffect(() => {
    if (!post) return;
    setTitle(post === "new" ? "" : post.title);
    setBody(post === "new" ? "" : post.body);
    setFailure(undefined);
  }, [post]);
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setFailure(undefined);
    try {
      onNews(await publishLauncherPost({ id: post === "new" ? null : (post?.id ?? null), title, body }));
      onClose();
    } catch (error) {
      setFailure(error);
    } finally {
      setPending(false);
    }
  };
  const error = failure ? (actionMessage(failure, "title") ?? actionMessage(failure, "body") ?? actionMessage(failure)) : undefined;
  return (
    <Dialog open={post !== undefined} onOpenChange={(open) => !open && !pending && onClose()}>
      <DialogContent>
        <form onSubmit={submit} className="grid gap-4">
          <DialogHeader>
            <DialogTitle>{t(post === "new" ? "newTitle" : "editTitle")}</DialogTitle>
            <DialogDescription>{t("hint")}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor={`${id}-title`}>{t("title")}</Label>
            <Input id={`${id}-title`} value={title} maxLength={100} required autoFocus onChange={(event) => setTitle(event.target.value)} />
          </div>
          <div className="grid gap-2">
            <Label htmlFor={`${id}-body`}>{t("body")}</Label>
            <Textarea id={`${id}-body`} value={body} maxLength={5000} rows={6} className="max-h-[40dvh] min-h-36" onChange={(event) => setBody(event.target.value)} />
          </div>
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={pending} onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button type="submit" disabled={pending}>
              {pending && <CubeSpinner />} {t(post === "new" ? "publish" : "save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
