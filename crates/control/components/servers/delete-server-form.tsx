import { deleteServer } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { useServerText } from "@/lib/i18n/server-text";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";

/** The danger-zone delete button: asks first, since a deleted server's files on the machine are gone. */
export function DeleteServerForm(props: { id: string; name: string }) {
  const t = useTranslations("servers");
  const tCommon = useTranslations("common");
  const serverText = useServerText();
  const form = useRef<HTMLFormElement>(null);
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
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
      <p className="max-w-md text-sm text-muted-foreground">{t("sections.danger.delete", { name: props.name })}</p>
      <Button type="button" variant="outline" className="text-danger hover:bg-destructive/15 hover:text-foreground" onClick={() => setOpen(true)}>
        <Trash2 /> {t("detail.delete")}
      </Button>
      <ConfirmDialog
        open={open}
        title={t("sections.danger.confirmTitle", { name: props.name })}
        text={t("sections.danger.delete", { name: props.name })}
        confirm={t("detail.delete")}
        cancel={tCommon("cancel")}
        pending={pending}
        error={error}
        destructive
        onClose={() => {
          setOpen(false);
          setError(undefined);
        }}
        onConfirm={() => {
          setPending(true);
          setError(undefined);
          form.current?.requestSubmit();
        }}
      />
    </Form>
  );
}
