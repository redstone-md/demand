import { Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import type { Action } from "volt-rs/actions";
import Form from "volt-rs/form";

import { useServerText } from "@/lib/i18n/server-text";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";

interface DeleteFormProps<Output> {
  /** Deletes what `id` names; it may redirect. */
  action: Action<{ id: string }, Output>;
  id: string;
  /** What goes and what stays; shown beside the button and in the dialog. */
  text: string;
  title: string;
  button: string;
}

/** A danger-zone delete button that asks first. Without JavaScript it posts at once. */
export function DeleteForm<Output>({ action, id, text, title, button }: DeleteFormProps<Output>) {
  const tCommon = useTranslations("common");
  const serverText = useServerText();
  const form = useRef<HTMLFormElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  return (
    <Form
      ref={form}
      action={action}
      onError={(failure) => {
        setPending(false);
        setError(serverText(failure instanceof Error ? failure.message : String(failure)));
      }}
      className="flex flex-wrap items-center justify-between gap-4"
    >
      <input type="hidden" name="id" value={id} />
      <p className="max-w-md text-sm text-muted-foreground">{text}</p>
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
        <Trash2 /> {button}
      </Button>
      <ConfirmDialog
        open={open}
        title={title}
        text={text}
        confirm={button}
        cancel={tCommon("cancel")}
        pending={pending}
        error={error}
        destructive
        returnFocus={opener}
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
