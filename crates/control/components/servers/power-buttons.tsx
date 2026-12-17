import { powerServer, type Power, type ServerView } from "@volt/api";
import { Play, Skull, Square } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

/** Start, Stop and Kill, each its own tiny form; only the ones that make sense for the current phase are shown. */
export function PowerButtons({ server }: { server: Pick<ServerView, "id" | "machineId" | "run"> }) {
  const t = useTranslations("servers.detail");
  const label = runLabel(server);
  if (label === "noMachine" || label === "machineOffline") return null;
  const running = label === "online" || isTransitional(label);
  const button = (action: Power, icon: ReactNode, text: string, variant: "default" | "outline", title?: string) => (
    <Form key={action} action={powerServer} className="max-sm:flex-1">
      <input type="hidden" name="id" value={server.id} />
      <input type="hidden" name="action" value={action} />
      <Button type="submit" variant={variant} title={title} className="max-sm:w-full">
        {icon} {text}
      </Button>
    </Form>
  );
  return (
    <div className="flex flex-wrap gap-2 max-sm:w-full">
      {running
        ? [
            label !== "stopping" && button("stop", <Square />, t("stop"), "default"),
            button("kill", <Skull />, t("kill"), "outline", t("killHint")),
          ]
        : button("start", <Play />, t("start"), "default")}
    </div>
  );
}
