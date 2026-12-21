import { powerServer, type Power, type ServerView } from "@volt/api";
import { Play, Skull, Square } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

interface PowerButtonsProps {
  server: Pick<ServerView, "id" | "machineId" | "run" | "capabilities">;
  /** A start would be refused now, as in a full library; the page says why. */
  blocked?: boolean;
}

/** Start, Stop and Kill, each its own tiny form; only the ones that make sense for the current phase are shown.
 * A refused action says why under the buttons. Kill's warning is its tooltip. */
export function PowerButtons({ server, blocked = false }: PowerButtonsProps) {
  const t = useTranslations("servers.detail");
  const serverText = useServerText();
  const [error, setError] = useState<string>();
  const label = runLabel(server);
  if (label === "noMachine" || label === "machineOffline" || !server.capabilities.includes("server.power")) return null;
  const running = label === "online" || isTransitional(label);
  const button = (action: Power, icon: ReactNode, text: string, variant: "default" | "outline", className = "") => (
    <Form
      key={action}
      action={powerServer}
      onSubmit={() => setError(undefined)}
      onError={(failure) => setError(serverText(failure instanceof Error ? failure.message : String(failure)))}
      className="@max-xl:flex-1"
    >
      <input type="hidden" name="id" value={server.id} />
      <input type="hidden" name="action" value={action} />
      <Button type="submit" variant={variant} disabled={action === "start" && blocked} title={action === "kill" ? t("killHint") : undefined} className={`@max-xl:w-full ${className}`}>
        {icon} {text}
      </Button>
    </Form>
  );
  return (
    <div className="flex max-w-md flex-wrap gap-2 @max-xl:w-full">
      {running
        ? [
            label !== "stopping" && button("stop", <Square />, t("stop"), "default"),
            label !== "waking" &&
              button("kill", <Skull />, t("kill"), "outline", "text-danger hover:bg-destructive/15 hover:text-foreground"),
          ]
        : button("start", <Play />, t("start"), "default")}
      {error && (
        <p role="alert" className="w-full text-sm text-danger">
          {error}
        </p>
      )}
    </div>
  );
}
