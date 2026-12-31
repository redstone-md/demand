import { publishLauncherPost, setLauncherPostPicture, type Post } from "@volt/api";
import { useEffect, useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { PictureField } from "@/components/launcher/picture-field";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const LIMIT = 4 * 1024 * 1024;

interface PostDialogProps {
  post?: Post | "new";
  onClose: () => void;
  onNews: (news: Post[]) => void;
}

/** Writes a post for players or changes one. */
export function PostDialog({ post, onClose, onNews }: PostDialogProps) {
  const t = useTranslations("launcher.studio.news");
  const id = useId();
  const actionMessage = useActionMessage();
  /** The post on the server; one whose picture was refused is there already and must not be published twice. */
  const [published, setPublished] = useState<Post>();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  /** A new picture, `null` to take the old one off, nothing to leave it. */
  const [picture, setPicture] = useState<{ file: File; url: string } | null>();
  const [pending, setPending] = useState(false);
  const [failure, setFailure] = useState<unknown>();
  useEffect(() => {
    if (!post) return;
    const known = post === "new" ? undefined : post;
    setPublished(known);
    setTitle(known?.title ?? "");
    setBody(known?.body ?? "");
    setPicture(undefined);
    setFailure(undefined);
  }, [post]);
  useEffect(() => () => void (picture && URL.revokeObjectURL(picture.url)), [picture]);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setFailure(undefined);
    try {
      let news = await publishLauncherPost({ id: published?.id ?? null, title, body });
      onNews(news);
      const current = published ? news.find((entry) => entry.id === published.id) : news[0];
      setPublished(current);
      if (picture !== undefined && current) {
        news = await setLauncherPostPicture({ id: current.id, ...(picture && { file: picture.file }) });
        onNews(news);
      }
      onClose();
    } catch (error) {
      setFailure(error);
    } finally {
      setPending(false);
    }
  };
  const error = failure ? (["title", "body", "file"].map((field) => actionMessage(failure, field)).find(Boolean) ?? actionMessage(failure)) : undefined;
  return (
    <Dialog open={post !== undefined} onOpenChange={(open) => !open && !pending && onClose()}>
      <DialogContent>
        <form onSubmit={submit} className="grid min-w-0 gap-4">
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
          <PictureField
            label={t("picture")}
            hint={t("pictureHint")}
            limit={LIMIT}
            pending={pending}
            url={picture === undefined ? published?.imageUrl : picture?.url}
            onPick={(file) => setPicture({ file, url: URL.createObjectURL(file) })}
            onClear={() => setPicture(published?.imageUrl ? null : undefined)}
          />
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
              {pending && <CubeSpinner />} {t(published ? "save" : "publish")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
