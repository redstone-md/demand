import { removeServerDomain, type DomainPanel, type DomainStatus, type ServerDomainView } from "@volt/api";
import { Globe, MoreVertical, Pencil, Plus, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useRouter } from "volt-rs/navigation";

import { TileEmpty } from "@/components/app/bento-tile";
import { CopyButton } from "@/components/app/copy-button";
import { ServerDomainDialog } from "@/components/domains/server-domain-dialog";
import { BY_COUNTRY, wayLabel } from "@/components/domains/ways";
import { FormSection } from "@/components/forms/form-section";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

const TONES: Record<DomainStatus, string> = {
  applied: "border-primary/40 text-link",
  pending: "text-muted-foreground",
  error: "border-destructive/50 text-danger",
};

/** The Domain section of a server's settings: its names, where each leads, and whether its records are applied. */
export function ServerDomainField({ serverId, panel }: { serverId: string; panel: DomainPanel }) {
  const t = useTranslations("domains.field");
  const actionMessage = useActionMessage();
  const router = useRouter();
  /** The name in the dialog; `null` for a new one. */
  const [edited, setEdited] = useState<ServerDomainView | null>();
  const [removing, setRemoving] = useState<string>();
  const [error, setError] = useState<string>();
  const { names, ways, zones } = panel;

  // The bridges answer for a new name within seconds, so its status is worth waiting for.
  const checking = names.some((name) => name.status === "pending" && name.leadsTo === BY_COUNTRY);
  useEffect(() => {
    if (!checking) return;
    const timer = setInterval(() => !document.hidden && router.refresh(), 4000);
    return () => clearInterval(timer);
  }, [checking, router]);

  const remove = async (domain: string) => {
    setRemoving(domain);
    setError(undefined);
    try {
      await removeServerDomain({ id: serverId, domain });
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setRemoving(undefined);
    }
  };

  return (
    <FormSection title={t("title")} description={t("lead")} icon={Globe}>
      {zones.length === 0 ? (
        <TileEmpty>
          {t("noZones")}{" "}
          <Link href="/domains" className="text-link underline-offset-4 hover:underline">
            {t("openDomains")}
          </Link>
        </TileEmpty>
      ) : (
        <div className="grid gap-4">
          {names.length === 0 ? (
            <TileEmpty>{t("empty")}</TileEmpty>
          ) : (
            <ul className="grid gap-2">
              {names.map((name) => (
                <NameRow
                  key={name.id}
                  name={name}
                  leads={ways.length > 1 ? wayLabel(ways.find((way) => way.id === name.leadsTo) ?? ways[0], t) : undefined}
                  removing={removing === name.id}
                  onEdit={() => setEdited(name)}
                  onRemove={() => remove(name.id)}
                />
              ))}
            </ul>
          )}
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          {names.length < panel.maxNames && (
            <Button variant={names.length ? "outline" : "default"} className="justify-self-start" onClick={() => setEdited(null)}>
              <Plus />
              {t(names.length ? "addMore" : "add")}
            </Button>
          )}
          {edited !== undefined && <ServerDomainDialog key={edited?.id ?? "new"} serverId={serverId} panel={panel} current={edited} onClose={() => setEdited(undefined)} />}
        </div>
      )}
    </FormSection>
  );
}

interface NameRowProps {
  name: ServerDomainView;
  /** Where it leads, once there is more than one place. */
  leads?: string;
  removing: boolean;
  onEdit: () => void;
  onRemove: () => void;
}

function NameRow({ name, leads, removing, onEdit, onRemove }: NameRowProps) {
  const t = useTranslations("domains.field");
  const serverText = useServerText();
  const shown = name.connect ?? name.host;
  return (
    <li className="grid gap-2 rounded-xl border bg-muted/40 py-3 pr-2 pl-4">
      <div className="flex items-center gap-2">
        <div className="min-w-0 flex-1">
          <p className="font-mono text-sm font-medium break-all">{shown}</p>
          <div className="mt-1.5 flex flex-wrap items-center gap-x-2.5 gap-y-1">
            <Badge variant="outline" className={cn("shrink-0", TONES[name.status])}>
              {t(`status.${name.status}`)}
            </Badge>
            {leads && <p className="min-w-0 text-xs text-muted-foreground">{t("leadsHere", { place: leads })}</p>}
          </div>
        </div>
        <CopyButton text={shown} label={t("copy", { name: name.host })} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" disabled={removing} aria-label={t("actions", { name: name.host })}>
              {removing ? <CubeSpinner /> : <MoreVertical />}
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onSelect={onEdit}>
              <Pencil />
              {t("change")}
            </DropdownMenuItem>
            <DropdownMenuItem variant="destructive" onSelect={onRemove}>
              <Trash2 />
              {t("remove")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      {name.message && <p className={cn("text-sm", name.status === "error" ? "text-danger" : "text-muted-foreground")}>{serverText(name.message)}</p>}
    </li>
  );
}
