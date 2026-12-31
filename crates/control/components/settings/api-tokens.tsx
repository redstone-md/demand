import { createApiToken, revokeApiToken, type ApiToken, type IssuedApiToken } from "@volt/api";
import { KeyRound } from "lucide-react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { ActionForm } from "@/components/forms/action-form";
import { RevocableRow } from "@/components/settings/revocable-row";
import { useUtcTime } from "@/lib/i18n/use-utc-time";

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
        <ul className="divide-y rounded-xl border text-sm">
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

/** One token with its revoke button. */
function TokenRow({ token }: { token: ApiToken }) {
  const t = useTranslations("settings.apiTokens");
  const time = useUtcTime();
  const used = token.lastUsedAt ? t("lastUsed", { time: time(token.lastUsedAt) }) : t("neverUsed");
  return (
    <RevocableRow
      id={token.id}
      title={
        <>
          {token.name} <span className="font-mono text-xs text-muted-foreground">…{token.hint}</span>
        </>
      }
      details={`${t("created", { time: time(token.createdAt) })} · ${used}`}
      action={revokeApiToken}
      revoke={t("revoke")}
      question={t("revokeTitle", { name: token.name })}
      warning={t("revokeText")}
    />
  );
}
