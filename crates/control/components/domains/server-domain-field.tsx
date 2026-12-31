import { removeServerDomain, type DomainPanel, type DomainStatus, type ServerDomainView } from "@volt/api";
import { Globe, Pencil, Plus, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useRouter } from "volt-rs/navigation";

import { TileEmpty } from "@/components/app/bento-tile";
import { CopyButton } from "@/components/app/copy-button";
import { SettingCard } from "@/components/app/setting-card";
import { RowMenu, SettingRow, SettingRows } from "@/components/app/setting-row";
import { useRowAction } from "@/components/app/use-row-action";
import { ServerDomainDialog } from "@/components/domains/server-domain-dialog";
import { BY_COUNTRY, wayLabel } from "@/components/domains/ways";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenuItem } from "@/components/ui/dropdown-menu";
import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

const TONES: Record<DomainStatus, string> = {
  applied: "border-primary/40 text-link",
  pending: "text-muted-foreground",
  error: "border-destructive/50 text-danger",
};

/** The Domain section of a server's settings: its names, where each leads, and whether its records are applied. */
export function ServerDomainField({ serverId, panel }: { serverId: string; panel: DomainPanel }) {
  const t = useTranslations("domains.field");
  const router = useRouter();
  const { busy, run, alert } = useRowAction();
  /** The name in the dialog; `null` for a new one. */
  const [edited, setEdited] = useState<ServerDomainView | null>();
  const { names, ways, zones } = panel;

  // The bridges answer for a new name within seconds, so its status is worth waiting for.
  const checking = names.some((name) => name.status === "pending" && name.leadsTo === BY_COUNTRY);
  useEffect(() => {
    if (!checking) return;
    const timer = setInterval(() => !document.hidden && router.refresh(), 4000);
    return () => clearInterval(timer);
  }, [checking, router]);

  const add = zones.length === 0 ? (
    <Button asChild size="sm" variant="outline">
      <Link href="/domains">
        <Globe /> {t("openDomains")}
      </Link>
    </Button>
  ) : names.length < panel.maxNames && (
    <Button size="sm" variant="outline" onClick={() => setEdited(null)}>
      <Plus /> {t("add")}
    </Button>
  );
  return (
    <SettingCard title={t("title")} description={t("lead")} icon={Globe} action={add}>
      {zones.length === 0 ? (
        <TileEmpty>{t("noZones")}</TileEmpty>
      ) : names.length === 0 ? (
        <TileEmpty>{t("empty")}</TileEmpty>
      ) : (
        <SettingRows>
          {names.map((name) => (
            <NameRow
              key={name.id}
              name={name}
              leads={ways.length > 1 ? wayLabel(ways.find((way) => way.id === name.leadsTo) ?? ways[0], t) : undefined}
              removing={busy.includes(name.id)}
              onEdit={() => setEdited(name)}
              onRemove={() => run(name.id, () => removeServerDomain({ id: serverId, domain: name.id }))}
            />
          ))}
        </SettingRows>
      )}
      {alert}
      {edited !== undefined && <ServerDomainDialog key={edited?.id ?? "new"} serverId={serverId} panel={panel} current={edited} onClose={() => setEdited(undefined)} />}
    </SettingCard>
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
    <SettingRow
      title={<span className="font-mono break-all">{shown}</span>}
      badge={
        <Badge variant="outline" className={cn("shrink-0", TONES[name.status])}>
          {t(`status.${name.status}`)}
        </Badge>
      }
      detail={
        (leads || name.message) && (
          <>
            {leads && <p>{t("leadsHere", { place: leads })}</p>}
            {name.message && <p className={cn(name.status === "error" && "text-danger")}>{serverText(name.message)}</p>}
          </>
        )
      }
    >
      <CopyButton text={shown} label={t("copy", { name: name.host })} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
      <RowMenu label={t("actions", { name: name.host })} busy={removing}>
        <DropdownMenuItem onSelect={onEdit}>
          <Pencil /> {t("change")}
        </DropdownMenuItem>
        <DropdownMenuItem variant="destructive" onSelect={onRemove}>
          <Trash2 /> {t("remove")}
        </DropdownMenuItem>
      </RowMenu>
    </SettingRow>
  );
}
