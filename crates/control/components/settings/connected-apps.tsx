import { disconnectApp, type ConnectedApp } from "@volt/api";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { RevocableRow } from "@/components/settings/revocable-row";
import { Badge } from "@/components/ui/badge";
import { useUtcTime } from "@/lib/i18n/use-utc-time";

/** The address an AI app connects to, and the apps let in with a disconnect button each. */
export function ConnectedApps({ apps, address }: { apps: ConnectedApp[]; address: string }) {
  const t = useTranslations("connections");
  const tCommon = useTranslations("common");
  const time = useUtcTime();
  return (
    <div className="space-y-4">
      <div className="space-y-2">
        <h3 className="text-sm font-medium">{t("address")}</h3>
        <div className="flex items-center gap-2">
          <code className="min-w-0 flex-1 rounded-lg border bg-muted/40 px-3 py-2 font-mono text-xs leading-relaxed break-all">{address}</code>
          <CopyButton text={address} label={t("copy")} copiedLabel={tCommon("copied")} failedLabel={tCommon("copyFailed")} />
        </div>
        <p className="text-sm text-muted-foreground">{t("addressText")}</p>
      </div>
      {apps.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t("empty")}</p>
      ) : (
        <ul className="divide-y rounded-md border text-sm">
          {apps.map((app) => (
            <RevocableRow
              key={app.id}
              id={app.id}
              title={
                <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                  <span className="max-w-full truncate">{app.name}</span>
                  <span className="max-w-full truncate font-mono text-xs text-muted-foreground">{app.host}</span>
                  <Badge variant="secondary">{t(app.scope)}</Badge>
                </span>
              }
              details={`${t("created", { time: time(app.createdAt) })} · ${app.lastUsedAt ? t("lastUsed", { time: time(app.lastUsedAt) }) : t("neverUsed")}`}
              action={disconnectApp}
              revoke={t("revoke")}
              question={t("revokeTitle", { name: app.name })}
              warning={t("revokeText")}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
