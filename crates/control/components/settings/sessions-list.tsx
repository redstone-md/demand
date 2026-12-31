import { revokeOtherSessions, revokeSession, type Session } from "@volt/api";
import Bowser from "bowser";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useLocale } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";

/** "Chrome · Windows" out of the browser's own description, or that itself when it is not a browser's. */
function deviceName(userAgent: string): string {
  if (!userAgent) return "—";
  const { browser, os } = Bowser.parse(userAgent);
  return [browser.name, os.name].filter(Boolean).join(" · ") || userAgent;
}

/** The devices signed in to the account. */
export function SessionsList({ sessions, current }: { sessions: Session[]; current: string }) {
  const t = useTranslations("settings.devices");
  const locale = useLocale();
  const formatTime = (seconds: number) =>
    new Date(seconds * 1000).toLocaleString(locale, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });
  return (
    <div className="space-y-4">
      <ul className="max-h-96 divide-y overflow-y-auto overscroll-contain rounded-xl border text-sm">
        {sessions.map((session) => (
          <li key={session.id} className="flex items-center justify-between gap-4 px-4 py-3">
            <div className="min-w-0">
              <p className="truncate" title={session.userAgent}>{deviceName(session.userAgent)}</p>
              <p className="text-xs text-muted-foreground">
                {t("signedIn", { time: formatTime(session.createdAt) })}
                {session.id === current && ` · ${t("current")}`}
              </p>
            </div>
            {session.id !== current && (
              <Form action={revokeSession}>
                <input type="hidden" name="id" value={session.id} />
                <Button type="submit" variant="ghost" size="sm">
                  {t("revoke")}
                </Button>
              </Form>
            )}
          </li>
        ))}
      </ul>
      {sessions.length > 1 && (
        <Form action={revokeOtherSessions}>
          <Button type="submit" variant="outline" size="sm">
            {t("revokeOthers")}
          </Button>
        </Form>
      )}
    </div>
  );
}
