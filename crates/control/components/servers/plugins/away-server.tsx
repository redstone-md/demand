import type { ServerView } from "@volt/api";
import { CloudOff, Play } from "lucide-react";
import { useTranslations } from "use-intl";

import { useRestart } from "@/components/servers/properties/use-restart";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

/** Shown while a server without a machine of its own sleeps: there are no files to list. */
export function AwayServer({ server }: { server: ServerView }) {
  const t = useTranslations("plugins.away");
  const { restart, error } = useRestart(server);
  return (
    <Empty className="rounded-2xl border bg-card py-12">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <CloudOff />
        </EmptyMedia>
        <EmptyTitle>{t("title")}</EmptyTitle>
        <EmptyDescription>{t("text")}</EmptyDescription>
      </EmptyHeader>
      {server.capabilities.includes("server.power") && (
        <EmptyContent>
          <Button onClick={() => void restart()}>
            <Play /> {t("start")}
          </Button>
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
        </EmptyContent>
      )}
    </Empty>
  );
}
