import type { ErrorProps } from "volt-rs";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

// A guard that refuses a loader answers with its status; the root error page renders it.
const statuses: Record<number, { key: "unauthorized" | "forbidden"; href: string }> = {
  401: { key: "unauthorized", href: "/sign-in" },
  403: { key: "forbidden", href: "/dashboard" },
};

export default function ErrorPage({ error, reset }: ErrorProps) {
  const t = useTranslations("errors");
  const text = useServerText();
  const status = error.status ? statuses[error.status] : undefined;
  return (
    <div className="mx-auto flex min-h-[60vh] max-w-md flex-col items-center justify-center gap-4 px-6 text-center">
      <h1 className="text-2xl font-semibold tracking-tight">{status ? t(`${status.key}.title`) : t("generic.title")}</h1>
      <p className="text-muted-foreground">{status ? t(`${status.key}.text`) : text(error.message)}</p>
      {status ? (
        <Button asChild variant="outline">
          <Link href={status.href}>{t(`${status.key}.action`)}</Link>
        </Button>
      ) : (
        <Button variant="outline" onClick={reset}>
          {t("generic.retry")}
        </Button>
      )}
    </div>
  );
}
