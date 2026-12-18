import { revokeOtherSessions, revokeSession, type Session } from "@volt/api";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useLocale } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";

export function SessionsList({ sessions, current }: { sessions: Session[]; current: string }) {
  const t = useTranslations("settings.devices");
  const locale = useLocale();
  const formatTime = (seconds: number) =>
    new Date(seconds * 1000).toLocaleString(locale, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });
  return (
    <div className="space-y-4">
      <ul className="divide-y rounded-md border text-sm">
        {sessions.map((session) => (
          <li key={session.id} className="flex items-center justify-between gap-4 px-4 py-3">
            <div className="min-w-0">
              <p className="truncate">{session.userAgent}</p>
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
