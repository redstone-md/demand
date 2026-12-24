import type { LauncherLink } from "@volt/api";
import { Plus, Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

const MAX_LINKS = 8;

/** Buttons on the launcher's first page. */
export function LinksForm({ links, onLinks }: { links: LauncherLink[]; onLinks: (links: LauncherLink[]) => void }) {
  const t = useTranslations("launcher.studio.links");
  const change = (at: number, part: Partial<LauncherLink>) => onLinks(links.map((link, index) => (index === at ? { ...link, ...part } : link)));
  return (
    <div className="grid gap-3">
      <p className="text-sm text-muted-foreground">{t("text")}</p>
      {links.length > 0 && (
        <ul className="grid gap-2.5">
          {links.map((link, index) => (
            <li key={index} className="grid grid-cols-[minmax(0,1fr)_auto] gap-2 @lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)_auto]">
              <Input value={link.label} maxLength={30} required placeholder={t("label")} aria-label={t("labelOf", { number: index + 1 })} onChange={(event) => change(index, { label: event.target.value })} />
              <Input
                type="url"
                value={link.url}
                maxLength={500}
                required
                placeholder="https://"
                aria-label={t("addressOf", { number: index + 1 })}
                className="@max-lg:col-span-2 @max-lg:row-start-2"
                onChange={(event) => change(index, { url: event.target.value })}
              />
              <Button type="button" size="icon" variant="ghost" aria-label={t("remove", { number: index + 1 })} onClick={() => onLinks(links.filter((_, at) => at !== index))}>
                <Trash2 />
              </Button>
            </li>
          ))}
        </ul>
      )}
      {links.length < MAX_LINKS && (
        <Button type="button" variant="outline" className="justify-self-start" onClick={() => onLinks([...links, { label: "", url: "" }])}>
          <Plus /> {t("add")}
        </Button>
      )}
    </div>
  );
}
