import { deleteServer } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { BackupsChoice } from "@/components/servers/backups-choice";
import { useServerText } from "@/lib/i18n/server-text";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";

/** The danger-zone delete button: asks first, since a deleted server's files on the machine are gone. Without JavaScript it posts at once. */
export function DeleteServerForm(props: { id: string; name: string }) {
  const t = useTranslations("servers");
  const tCommon = useTranslations("common");
  const serverText = useServerText();
  const form = useRef<HTMLFormElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [backups, setBackups] = useState(false);
  const [error, setError] = useState<string>();
  return (
    <Form
      ref={form}
      action={deleteServer}
      onError={(failure) => {
        setPending(false);
        setError(serverText(failure instanceof Error ? failure.message : String(failure)));
      }}
      className="flex flex-wrap items-center justify-between gap-4"
    >
      <input type="hidden" name="id" value={props.id} />
      {backups && <input type="hidden" name="deleteBackups" value="on" />}
      <p className="max-w-md text-sm text-muted-foreground">{t("sections.danger.delete", { name: props.name })}</p>
      {/* A submit button, so the form still posts without JavaScript; with it, the click asks first. */}
      <Button
        ref={opener}
        type="submit"
        variant="outline"
        className="text-danger hover:bg-destructive/15 hover:text-foreground"
        onClick={(event) => {
          event.preventDefault();
          setOpen(true);
        }}
      >
        <Trash2 /> {t("detail.delete")}
      </Button>
      <ConfirmDialog
        open={open}
        title={t("sections.danger.confirmTitle", { name: props.name })}
        text={t("sections.danger.confirmText")}
        confirm={backups ? t("sections.danger.backups.confirm") : t("detail.delete")}
        cancel={tCommon("cancel")}
        pending={pending}
        error={error}
        destructive
        returnFocus={opener}
        onClose={() => {
          setOpen(false);
          setBackups(false);
          setError(undefined);
        }}
        onConfirm={() => {
          setPending(true);
          setError(undefined);
          form.current?.requestSubmit();
        }}
      >
        <BackupsChoice serverId={props.id} checked={backups} disabled={pending} onChange={setBackups} />
      </ConfirmDialog>
    </Form>
  );
}
