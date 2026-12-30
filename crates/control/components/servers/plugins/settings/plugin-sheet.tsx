import type { InstalledItem } from "@volt/api";
import { TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { itemTitle } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { PermissionsEditor } from "@/components/servers/plugins/settings/permissions-editor";
import { SettingsEditor } from "@/components/servers/plugins/settings/settings-editor";
import { usePluginSettings } from "@/components/servers/plugins/settings/use-plugin-settings";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useLeaveGuard } from "@/lib/use-leave-guard";

interface PluginSheetProps {
  serverId: string;
  item: InstalledItem | null;
  /** Whether the game runs now. */
  online: boolean;
  onClose: () => void;
}

/** One Rust plugin beside the list: its settings and its permissions. */
export function PluginSheet({ item, ...rest }: PluginSheetProps) {
  return item && <OpenSheet key={item.fileName} item={item} {...rest} />;
}

function OpenSheet({ serverId, item, online, onClose }: PluginSheetProps & { item: InstalledItem }) {
  const t = useTranslations("plugins.sheet");
  const title = itemTitle(item);
  const settings = usePluginSettings(serverId, item.fileName, title);
  const permissions = item.source?.permissions ?? [];
  const requires = item.source?.requires ?? [];
  useLeaveGuard(settings.changes > 0, t("leave"));
  const close = () => {
    if (settings.changes === 0 || window.confirm(t("leave"))) onClose();
  };
  return (
    <Sheet open onOpenChange={(open) => !open && close()}>
      <SheetContent className="gap-0 sm:max-w-xl">
        <SheetHeader className="flex-row items-center gap-3 border-b px-5 py-4 pr-12 text-left">
          <ProjectIcon title={title} iconUrl={item.project?.iconUrl} color={item.project?.color} />
          <div className="min-w-0">
            <SheetTitle className="truncate">{title}</SheetTitle>
            <SheetDescription className="truncate">
              {[item.version?.number, item.source?.author].filter(Boolean).join(" · ") || item.fileName}
            </SheetDescription>
          </div>
        </SheetHeader>
        {(item.problem || requires.length > 0) && (
          <div className="flex flex-col gap-1 border-b px-5 py-3 text-sm">
            {item.problem && (
              <p className="flex items-start gap-2 text-danger">
                <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                <span className="min-w-0 break-words">{item.problem}</span>
              </p>
            )}
            {requires.length > 0 && <p className="text-muted-foreground">{t("requires", { names: requires.join(", ") })}</p>}
          </div>
        )}
        <Tabs defaultValue="settings" className="min-h-0 flex-1 gap-0">
          <div className="border-b px-5 py-3">
            <TabsList>
              <TabsTrigger value="settings">{t("settings")}</TabsTrigger>
              <TabsTrigger value="permissions">
                {t("permissions")}
                <span className="rounded-full bg-muted px-1.5 text-xs tabular-nums">{permissions.length}</span>
              </TabsTrigger>
            </TabsList>
          </div>
          <TabsContent value="settings" className="flex min-h-0 flex-col">
            <SettingsEditor settings={settings} />
          </TabsContent>
          <TabsContent value="permissions" className="flex min-h-0 flex-col">
            <PermissionsEditor serverId={serverId} file={item.fileName} permissions={permissions} online={online} />
          </TabsContent>
        </Tabs>
      </SheetContent>
    </Sheet>
  );
}
