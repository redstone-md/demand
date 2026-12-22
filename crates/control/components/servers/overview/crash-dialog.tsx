import type { CrashView, ServerView } from "@volt/api";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { useCrashText } from "@/components/servers/overview/use-crash-text";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";

interface CrashDialogProps {
  server: ServerView;
  /** Newest first. */
  crashes: CrashView[];
  /** The button that opens it. */
  children: ReactNode;
}

/** The last crashes with what the server printed before each one. */
export function CrashDialog({ server, crashes, children }: CrashDialogProps) {
  const t = useTranslations("servers.crash");
  return (
    <Dialog>
      <DialogTrigger asChild>{children}</DialogTrigger>
      <DialogContent className="max-h-[85dvh] grid-rows-[auto_minmax(0,1fr)] sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("past")}</DialogTitle>
          <DialogDescription>{t("pastText")}</DialogDescription>
        </DialogHeader>
        <ul className="-mr-3 grid min-w-0 content-start gap-3 overflow-y-auto overscroll-contain pr-3">
          {crashes.map((crash, index) => (
            <Crash key={crash.at} server={server} crash={crash} open={index === 0} />
          ))}
        </ul>
      </DialogContent>
    </Dialog>
  );
}

function Crash({ server, crash, open }: { server: ServerView; crash: CrashView; open: boolean }) {
  const t = useTranslations("servers.crash");
  const text = useCrashText(server);
  return (
    <li className="grid min-w-0 gap-2.5 rounded-xl border bg-card p-4">
      <div className="grid gap-0.5">
        <p className="text-sm font-semibold">{text.headline(crash)}</p>
        <p className="text-xs text-muted-foreground">{text.facts(crash)}</p>
      </div>
      {crash.evidence && <p className="font-mono text-xs break-words text-danger">{crash.evidence}</p>}
      {crash.lines.length > 0 && (
        <details className="min-w-0 text-sm" open={open}>
          <summary className="w-fit cursor-pointer text-link underline-offset-4 hover:underline">{t("log", { count: crash.lines.length })}</summary>
          {/* Reversed, so it opens at the last line: that is where the reason is. */}
          <div tabIndex={0} data-vaul-no-drag className="mt-2 flex max-h-72 flex-col-reverse overflow-auto rounded-lg border bg-console p-3 text-console-foreground">
            <pre className="font-mono text-xs whitespace-pre-wrap break-words">{crash.lines.join("\n")}</pre>
          </div>
        </details>
      )}
    </li>
  );
}
