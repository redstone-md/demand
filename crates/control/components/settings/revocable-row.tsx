import { Trash2 } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import type { Action } from "volt-rs/actions";
import Form from "volt-rs/form";

import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

interface RevocableRowProps {
  id: string;
  title: ReactNode;
  details: string;
  /** Takes the access away. */
  action: Action<{ id: string }, null>;
  revoke: string;
  question: string;
  warning: string;
}

/** One token or app that holds access; taking it away asks first. Without JavaScript the button posts at once. */
export function RevocableRow({ id, title, details, action, revoke, question, warning }: RevocableRowProps) {
  const tCommon = useTranslations("common");
  const serverText = useServerText();
  const form = useRef<HTMLFormElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  return (
    <li className="flex items-center justify-between gap-4 px-4 py-3">
      <div className="min-w-0 space-y-1">
        <div className="truncate">{title}</div>
        <p className="text-xs text-muted-foreground">{details}</p>
      </div>
      <Form
        ref={form}
        action={action}
        onError={(failure) => {
          setPending(false);
          setError(serverText(failure instanceof Error ? failure.message : String(failure)));
        }}
      >
        <input type="hidden" name="id" value={id} />
        <Button
          ref={opener}
          type="submit"
          variant="ghost"
          size="sm"
          onClick={(event) => {
            event.preventDefault();
            setOpen(true);
          }}
        >
          <Trash2 /> <span className="max-sm:sr-only">{revoke}</span>
        </Button>
        <ConfirmDialog
          open={open}
          title={question}
          text={warning}
          confirm={revoke}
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
    </li>
  );
}
