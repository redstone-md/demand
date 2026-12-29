import { readPluginPermissions, setPluginPermission, type PermissionGroup } from "@volt/api";
import { PowerOff } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Switch } from "@/components/ui/switch";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface PermissionsEditorProps {
  serverId: string;
  file: string;
  permissions: string[];
  online: boolean;
}

/** What a plugin lets players and admins do, read from the running game and changed in it. */
export function PermissionsEditor({ serverId, file, permissions, online }: PermissionsEditorProps) {
  const t = useTranslations("plugins.sheet");
  const actionMessage = useActionMessage();
  const [groups, setGroups] = useState<PermissionGroup[]>();
  const [error, setError] = useState<string>();
  /** The permission and group being changed; the game takes one change at a time. */
  const [pending, setPending] = useState<string>();
  const wanted = online && permissions.length > 0;

  const load = useCallback(async () => {
    setError(undefined);
    try {
      setGroups((await readPluginPermissions({ id: serverId })).groups);
    } catch (failure) {
      setError(actionMessage(failure));
    }
  }, [actionMessage, serverId]);
  useEffect(() => {
    if (wanted) void load();
  }, [wanted, serverId]);

  if (permissions.length === 0) return <p className="px-5 py-10 text-center text-sm text-muted-foreground">{t("noPermissions")}</p>;
  if (!online) {
    return (
      <Empty className="py-12">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <PowerOff />
          </EmptyMedia>
          <EmptyTitle>{t("offline")}</EmptyTitle>
          <EmptyDescription>{t("offlineText")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }

  const change = async (group: string, permission: string, allowed: boolean) => {
    setPending(`${group} ${permission}`);
    setError(undefined);
    try {
      await setPluginPermission({ id: serverId, file, group, permission, allowed });
      setGroups((current) =>
        current?.map((entry) => {
          if (entry.name !== group) return entry;
          const rest = entry.permissions.filter((name) => name !== permission);
          return { ...entry, permissions: allowed ? [...rest, permission] : rest };
        }),
      );
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(undefined);
    }
  };
  const names: Record<string, string> = { default: t("everyone"), admin: t("admins") };
  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      <p className="text-sm text-muted-foreground">{t("permissionsText")}</p>
      {error && (
        <div role="alert" className="mt-3 flex flex-wrap items-center gap-3 text-sm text-danger">
          <p className="min-w-0 flex-1">{error}</p>
          {!groups && (
            <Button size="sm" variant="outline" onClick={() => void load()}>
              {t("reload")}
            </Button>
          )}
        </div>
      )}
      {!groups ? (
        !error && (
          <p role="status" className="mt-4 flex items-center gap-2 text-sm text-muted-foreground">
            <CubeSpinner /> {t("loading")}
          </p>
        )
      ) : (
        <table className="mt-3 w-full text-sm">
          <thead>
            <tr className="border-b text-xs text-muted-foreground">
              <th className="py-2 text-left font-medium">{t("permissions")}</th>
              {groups.map((group) => (
                <th key={group.name} className="w-20 py-2 text-center font-medium">
                  {names[group.name] ?? group.name}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="divide-y">
            {permissions.map((permission) => (
              <tr key={permission}>
                <td className="py-3 pr-3 font-mono text-xs break-all">{permission}</td>
                {groups.map((group) => (
                  <td key={group.name} className="py-3 text-center">
                    <Switch
                      className="align-middle"
                      checked={group.permissions.includes(permission)}
                      disabled={pending !== undefined}
                      aria-busy={pending === `${group.name} ${permission}`}
                      aria-label={t("grant", { permission, group: names[group.name] ?? group.name })}
                      onCheckedChange={(allowed) => void change(group.name, permission, allowed)}
                    />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
