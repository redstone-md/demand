import { finishDrive } from "@volt/api";
import { useId, useState } from "react";
import { useActionState } from "volt-rs/actions";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

/** Codes the finish action gives for a paste it cannot use; other errors arrive as text. */
const PROBLEMS = ["expired", "otherAccount", "mismatch", "cancelled", "malformed"] as const;
type ProblemCode = (typeof PROBLEMS)[number];

/** The step after Connect for a drive on Demand's built-in client: the provider redirects to a loopback address
 * that does not load, and the owner pastes that address here to finish. */
export function PasteDrivePanel({ drive, owner, onClose }: { drive: string; owner: string; onClose: () => void }) {
  const t = useTranslations("storage.drives.paste");
  const id = `${useId()}-url`;
  // Controlled, so a refused paste stays in the field to be corrected.
  const [url, setUrl] = useState("");
  const [state, dispatch, pending, error] = useActionState(finishDrive, null);
  const codes = error?.fieldErrors?.url ?? [];
  const problems = codes.map((code) =>
    PROBLEMS.includes(code as ProblemCode) ? t(`errors.${code as ProblemCode}`) : code,
  );
  if (error && !error.fieldErrors) problems.push(error.message);
  const connected = state && !error ? state.name : undefined;
  return (
    <form action={dispatch as (formData: FormData) => void} className="grid gap-2 rounded-lg bg-muted/40 p-3">
      <input type="hidden" name="drive" value={drive} />
      {/* Finishes only the attempt for this account, even if a later Connect for another one replaced it. */}
      {owner && <input type="hidden" name="owner" value={owner} />}
      <ol className="list-decimal space-y-1 pl-4 text-xs leading-relaxed text-muted-foreground">
        <li>{t("allow")}</li>
        <li>{t("copy")}</li>
      </ol>
      <Label htmlFor={id} className="text-xs">
        {t("label")}
      </Label>
      <Input
        id={id}
        name="url"
        value={url}
        onChange={(event) => setUrl(event.target.value)}
        required
        autoComplete="off"
        spellCheck={false}
        placeholder="http://127.0.0.1:47913/storage/oauth/…"
        aria-invalid={problems.length > 0 || undefined}
        aria-describedby={problems.length > 0 ? `${id}-error` : undefined}
      />
      {problems.length > 0 && (
        <p id={`${id}-error`} role="alert" className="text-xs text-danger">
          {problems.join(" ")}
        </p>
      )}
      {connected && (
        <p role="status" className="text-xs text-muted-foreground">
          {t("connected", { name: connected })}
        </p>
      )}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" size="sm" disabled={pending}>
          {t("finish")}
        </Button>
        <Button type="button" size="sm" variant="ghost" onClick={onClose}>
          {t("close")}
        </Button>
      </div>
    </form>
  );
}
