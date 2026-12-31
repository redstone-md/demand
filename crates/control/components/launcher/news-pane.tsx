import { deleteLauncherPost, type Post } from "@volt/api";
import { Newspaper, Pencil, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { plain } from "@/components/launcher/plain";
import { PostDialog } from "@/components/launcher/post-dialog";
import { useNotify } from "@/components/servers/plugins/toasts";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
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
              {post.imageUrl && <img src={post.imageUrl} alt="" loading="lazy" className="mt-1 h-14 w-20 shrink-0 rounded-lg object-cover @max-sm:hidden" />}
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
