import { Download } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { INSTALLERS, SYSTEMS, visitorSystem, type System } from "@/components/servers/launcher/relic";
import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

const NAMES: Record<System, string> = { windows: "Windows", macos: "macOS", linux: "Linux" };

/** The launcher's installer for the visitor's system, with the others one press away. */
export function InstallRelic() {
  const t = useTranslations("launcher.play");
  const [system, setSystem] = useState<System>("windows");
  const [phone, setPhone] = useState(false);
  useEffect(() => {
    const own = visitorSystem();
    if (own) setSystem(own);
    else setPhone(true);
  }, []);
  const get = (href: string, label: string) => (
    <Button asChild size="lg" className="h-11 w-full min-w-0">
      <a href={href}>
        <Download /> <span className="truncate">{label}</span>
      </a>
    </Button>
  );
  const note = (text: string) => <p className="text-xs text-muted-foreground">{text}</p>;
  return (
    <div className="grid min-w-0 gap-3">
      {phone && <p className="rounded-xl border bg-muted/40 px-4 py-3 text-sm">{t("phone")}</p>}
      <Tabs value={system} onValueChange={(next) => setSystem(next as System)} className="min-w-0 gap-3">
        <TabsList aria-label={t("system")} className="w-full group-data-[orientation=horizontal]/tabs:h-11">
          {SYSTEMS.map((name) => (
            <TabsTrigger key={name} value={name}>
              {NAMES[name]}
            </TabsTrigger>
          ))}
        </TabsList>
        <TabsContent value="windows" className="grid gap-2">
          {get(INSTALLERS.windows, t("download", { system: "Windows" }))}
          {note(t("windowsNote"))}
        </TabsContent>
        <TabsContent value="macos" className="grid gap-2">
          {get(INSTALLERS.macos, t("download", { system: "macOS" }))}
          {note(t("macosNote"))}
        </TabsContent>
        <TabsContent value="linux" className="grid min-w-0 gap-2">
          <div className="grid grid-cols-2 gap-2">
            {get(INSTALLERS.deb, "Debian, Ubuntu")}
            {get(INSTALLERS.rpm, "Fedora")}
          </div>
          {note(t("linuxNote"))}
          <div className="flex h-11 min-w-0 items-center gap-1 rounded-xl border bg-background/60 pr-1 pl-4">
            <code className="min-w-0 flex-1 truncate text-xs" title={INSTALLERS.command}>
              {INSTALLERS.command}
            </code>
            <CopyButton text={INSTALLERS.command} label={t("copyCommand")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
          </div>
        </TabsContent>
      </Tabs>
    </div>
  );
}
