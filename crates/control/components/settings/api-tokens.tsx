import { createApiToken, revokeApiToken, type ApiToken, type IssuedApiToken } from "@volt/api";
import { KeyRound, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useLocale } from "volt-rs/navigation";

import { CopyButton } from "@/components/app/copy-button";
import { ActionForm } from "@/components/forms/action-form";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

/** Personal API tokens: a create form that shows the secret once, and the list with a revoke button per token. */
export function ApiTokens({ tokens }: { tokens: ApiToken[] }) {
  const t = useTranslations("settings.apiTokens");
  const issued = (output: IssuedApiToken) => <IssuedToken secret={output.secret} />;
  return (
    <div className="space-y-4">
      <ActionForm
        action={createApiToken}
        fields={[{ name: "name", label: t("name"), hint: t("nameHint"), autoComplete: "off", required: true }]}
        submit={t("create")}
        result={issued}
      />
      {tokens.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t("empty")}</p>
      ) : (
        <ul className="divide-y rounded-md border text-sm">
          {tokens.map((token) => (
            <TokenRow key={token.id} token={token} />
          ))}
        </ul>
      )}
    </div>
  );
}

function IssuedToken({ secret }: { secret: string }) {
  const t = useTranslations("settings.apiTokens");
  const tCommon = useTranslations("common");
  return (
    <div className="grid gap-3 rounded-xl border border-primary/40 bg-primary/10 p-4">
      <div>
        <h3 className="flex items-center gap-2 font-semibold">
          <KeyRound className="size-4" aria-hidden="true" /> {t("issuedTitle")}
        </h3>
        <p className="text-sm text-muted-foreground">{t("issuedText")}</p>
      </div>
      <div className="flex items-start gap-2">
        <pre className="min-w-0 flex-1 rounded-lg border bg-muted/40 px-3 py-2 font-mono text-xs leading-relaxed whitespace-pre-wrap break-all">
          <span className="text-muted-foreground select-none">Authorization: Bearer </span>
          {secret}
        </pre>
        <CopyButton text={secret} label={t("copy")} copiedLabel={tCommon("copied")} failedLabel={tCommon("copyFailed")} />
      </div>
    </div>
  );
}

/** One token; revoking asks first. Without JavaScript the button posts at once. */
function TokenRow({ token }: { token: ApiToken }) {
  const t = useTranslations("settings.apiTokens");
  const tCommon = useTranslations("common");
  const serverText = useServerText();
  const locale = useLocale();
  const form = useRef<HTMLFormElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const formatTime = (seconds: number) =>
    new Date(seconds * 1000).toLocaleString(locale, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });
  const used = token.lastUsedAt ? t("lastUsed", { time: formatTime(token.lastUsedAt) }) : t("neverUsed");
  return (
    <li className="flex items-center justify-between gap-4 px-4 py-3">
      <div className="min-w-0">
        <p className="truncate">
          {token.name} <span className="font-mono text-xs text-muted-foreground">…{token.hint}</span>
        </p>
        <p className="text-xs text-muted-foreground">
          {t("created", { time: formatTime(token.createdAt) })} · {used}
        </p>
      </div>
      <Form
        ref={form}
        action={revokeApiToken}
        onError={(failure) => {
          setPending(false);
          setError(serverText(failure instanceof Error ? failure.message : String(failure)));
        }}
      >
        <input type="hidden" name="id" value={token.id} />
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
          <Trash2 /> {t("revoke")}
        </Button>
        <ConfirmDialog
          open={open}
          title={t("revokeTitle", { name: token.name })}
          text={t("revokeText")}
          confirm={t("revoke")}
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
