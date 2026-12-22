import type { ServerView } from "@volt/api";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";

/** What players type to join, with a button that copies it; nothing while it is unknown. */
export function ConnectBar({ server }: { server: ServerView }) {
  const t = useTranslations("servers.detail");
  if (!server.address) return null;
  return (
    <div className="flex h-9 max-w-full min-w-0 items-center gap-1 rounded-lg border bg-background/60 pr-0.5 pl-3 backdrop-blur-md @max-xl:w-full">
      <span className="min-w-0 flex-1 truncate font-mono text-sm font-semibold" title={server.address}>
        {server.address}
      </span>
      <CopyButton text={server.address} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
    </div>
  );
}
