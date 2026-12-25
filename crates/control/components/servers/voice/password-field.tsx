import { useState } from "react";
import { useTranslations } from "use-intl";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { VoiceField } from "@/components/servers/voice/voice-form";

/** A password nobody can read back: an untouched field keeps it, and a switch takes it away. */
export function PasswordField({ id, label, locked }: { id: string; label: string; locked: boolean }) {
  const t = useTranslations("voice.edit");
  const [removed, setRemoved] = useState(false);
  return (
    <VoiceField id={id} label={label}>
      <Input id={id} name="password" type="password" maxLength={64} autoComplete="new-password" disabled={removed} placeholder={t(locked && !removed ? "passwordKeep" : "passwordNone")} />
      {locked && (
        <div className="flex items-center gap-2">
          <Switch id={`${id}-remove`} name="unlock" size="sm" checked={removed} onCheckedChange={setRemoved} />
          <Label htmlFor={`${id}-remove`} className="text-xs font-normal text-muted-foreground">
            {t("removePassword")}
          </Label>
        </div>
      )}
    </VoiceField>
  );
}

/** What a form with a `PasswordField` asks for: `null` keeps the password, an empty one takes it away. */
export const passwordOf = (values: FormData): string | null => (values.has("unlock") ? "" : String(values.get("password") ?? "") || null);
