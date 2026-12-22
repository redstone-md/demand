import { ExternalLink, KeyRound, ShieldCheck, Upload } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

const CONSOLE = "https://console.curseforge.com";
const STEPS = [0, 1, 2] as const;

/** The catalogue before an admin added CurseForge's key: how to get one, and the way that works without it. */
export function MapsWithoutKey({ admin, onImport }: { admin: boolean; onImport: () => void }) {
  const t = useTranslations("saves.maps.noKey");
  return (
    <div className="grid flex-1 place-items-center rounded-2xl border bg-card p-5 @xl:p-8">
      <div className="grid w-full max-w-xl gap-6">
        <div className="grid gap-2">
          <span className="mb-1 grid size-11 place-items-center rounded-xl bg-primary/15 text-link" aria-hidden="true">
            <KeyRound className="size-5" />
          </span>
          <h2 className="text-lg font-semibold text-balance">{t("title")}</h2>
          <p className="text-sm leading-relaxed text-muted-foreground">{t(admin ? "admin" : "member")}</p>
        </div>
        {admin && (
          <>
            <ol className="grid gap-2.5 text-sm">
              {STEPS.map((step) => (
                <li key={step} className="flex items-center gap-3">
                  <span aria-hidden="true" className="grid size-6 shrink-0 place-items-center rounded-full bg-primary/15 text-xs font-semibold text-link">
                    {step + 1}
                  </span>
                  {t(`steps.${step}`)}
                </li>
              ))}
            </ol>
            <div className="flex flex-wrap gap-2">
              <Button asChild>
                <a href={CONSOLE} target="_blank" rel="noreferrer">
                  <ExternalLink /> {t("console")}
                </a>
              </Button>
              <Button asChild variant="outline">
                <Link href="/admin">
                  <ShieldCheck /> {t("settings")}
                </Link>
              </Button>
            </div>
          </>
        )}
        <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-5">
          <p className="min-w-0 flex-1 basis-56 text-sm text-muted-foreground">{t("importText")}</p>
          <Button variant="outline" size="sm" onClick={onImport}>
            <Upload /> {t("import")}
          </Button>
        </div>
      </div>
    </div>
  );
}
