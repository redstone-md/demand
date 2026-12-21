import type { DriveOption, OwnerChoice } from "@volt/api";
import { Cloud, CloudCog } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { OwnerSelect } from "@/components/team/owners";
import { PasteDrivePanel } from "@/components/storage/paste-drive-panel";
import { Button } from "@/components/ui/button";

interface ConnectDrivesTileProps {
  drives: DriveOption[];
  /** Admins see which variables enable a drive that is not set up. */
  admin: boolean;
  /** Accounts the drive can be connected to, the viewer's first. */
  owners: OwnerChoice[];
}

/** Consumer clouds connected with OAuth; a drive without an app on this instance is shown disabled. */
export function ConnectDrivesTile({ drives, admin, owners }: ConnectDrivesTileProps) {
  const t = useTranslations("storage.drives");
  const kinds = useTranslations("storage.kinds");
  // The OAuth callback returns to the Storage page in this locale.
  const locale = useLocale();
  const [owner, setOwner] = useState(owners[0]?.id ?? "");
  const chosenOwner = owners.length > 1 ? owner : "";
  // The drive waiting for its pasted address, after Connect opened the provider in a new tab, and the account
  // that Connect was for.
  const [pasting, setPasting] = useState<{ kind: string; owner: string } | null>(null);
  const query = new URLSearchParams({ locale, ...(chosenOwner && { owner: chosenOwner }) });
  return (
    <BentoTile title={t("title")} icon={CloudCog}>
      <p className="text-xs leading-relaxed text-muted-foreground">{t("lead")}</p>
      <OwnerSelect owners={owners} value={owner} onChange={setOwner} />
      <ul className="grid gap-2">
        {drives.map((drive) => {
          const hintId = `drive-${drive.kind}-hint`;
          return (
            <li key={drive.kind} className="grid gap-1 rounded-xl border p-3">
              <div className="flex items-center justify-between gap-3">
                <span className="flex items-center gap-2 text-sm font-medium">
                  <Cloud className="size-4 text-muted-foreground" aria-hidden="true" />
                  {kinds(drive.kind)}
                </span>
                {drive.enabled ? (
                  <Button asChild size="sm" variant="outline">
                    {/* A full page load: the route redirects to the provider's consent page. A built-in
                        client cannot come back here, so the provider opens in a new tab and this one waits. */}
                    <a
                      href={`${drive.connectPath}?${query}`}
                      aria-label={`${t("connect")}: ${kinds(drive.kind)}`}
                      {...(drive.paste && {
                        target: "_blank",
                        rel: "noopener noreferrer",
                        onClick: () => setPasting({ kind: drive.kind, owner: chosenOwner }),
                        // A middle click opens the tab without a click event.
                        onAuxClick: (event: { button: number }) =>
                          event.button === 1 && setPasting({ kind: drive.kind, owner: chosenOwner }),
                      })}>
                      {t("connect")}
                    </a>
                  </Button>
                ) : (
                  <Button size="sm" variant="outline" disabled aria-describedby={hintId}>
                    {t("connect")}
                  </Button>
                )}
              </div>
              {pasting?.kind === drive.kind && (
                <PasteDrivePanel drive={drive.kind} owner={pasting.owner} onClose={() => setPasting(null)} />
              )}
              {!drive.enabled && (
                <p id={hintId} className="text-xs leading-relaxed text-muted-foreground">
                  {t("notSetUp")}{" "}
                  {admin && (
                    <span>
                      {t.rich("adminHint", {
                        prefix: drive.envPrefix,
                        uri: drive.redirectUri,
                        code: (chunks) => <code className="font-mono text-foreground/80">{chunks}</code>,
                      })}
                    </span>
                  )}
                </p>
              )}
            </li>
          );
        })}
      </ul>
    </BentoTile>
  );
}
