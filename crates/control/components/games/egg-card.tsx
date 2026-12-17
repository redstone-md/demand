import { deleteEgg, type EggSummary } from "@volt/api";
import { Gamepad2, Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

/** One egg of the catalogue: name, author, format, default image and its variable count. */
export function EggCard({ egg, canManage }: { egg: EggSummary; canManage: boolean }) {
  const t = useTranslations("games");
  return (
    <li className="flex min-w-0 flex-col gap-3 rounded-2xl border bg-card p-5">
      <div className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-muted" aria-hidden="true">
          <Gamepad2 className="size-5" />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="truncate font-semibold">{egg.name}</h2>
          <p className="truncate text-sm text-muted-foreground">{egg.author}</p>
        </div>
        <Badge variant="secondary" className="font-mono">
          {egg.format}
        </Badge>
      </div>
      {egg.description && <p className="line-clamp-3 text-sm leading-relaxed text-muted-foreground">{egg.description}</p>}
      <div className="mt-auto flex items-center gap-3 border-t pt-3 text-xs text-muted-foreground">
        <span className="min-w-0 flex-1 truncate font-mono" title={egg.image ?? undefined}>
          {egg.image ?? "—"}
        </span>
        <span className="shrink-0">{t("variables", { count: egg.variables })}</span>
        {canManage && (
          <Form action={deleteEgg} className="-my-1 shrink-0">
            <input type="hidden" name="id" value={egg.id} />
            <Button
              type="submit"
              variant="ghost"
              size="icon"
              className="size-8 text-muted-foreground hover:bg-destructive/15 hover:text-foreground"
              aria-label={t("remove", { name: egg.name })}
              title={t("remove", { name: egg.name })}
            >
              <Trash2 />
            </Button>
          </Form>
        )}
      </div>
    </li>
  );
}
