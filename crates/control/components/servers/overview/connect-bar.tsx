import type { ServerView } from "@volt/api";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";

/** What players type to join, large, with a button that copies it; nothing while it is unknown. */
export function ConnectBar({ server }: { server: ServerView }) {
  const t = useTranslations("servers.detail");
  if (!server.address) return null;
  return (
    <div className="flex w-fit max-w-full min-w-0 items-center gap-1 rounded-xl border bg-background/60 py-1 pr-1 pl-3.5 backdrop-blur-md">
      <span className="min-w-0 truncate font-mono text-base font-semibold @xl:text-lg" title={server.address}>
        {server.address}
      </span>
      <CopyButton text={server.address} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
    </div>
  );
}
