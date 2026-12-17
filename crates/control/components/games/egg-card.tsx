import { deleteEgg, type EggSummary } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { GameIcon } from "@/components/games/game-art";
import { OriginBadge } from "@/components/games/origin-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

/** One egg of the catalogue: name, author, origin, default image and its variable count; the card opens it. */
export function EggCard({ egg, canManage }: { egg: EggSummary; canManage: boolean }) {
  const t = useTranslations("games");
  return (
    <li className="relative flex min-w-0 flex-col gap-3 rounded-2xl border bg-card p-5 transition-colors hover:border-primary/50">
      <div className="flex items-start gap-3">
        <GameIcon name={egg.name} seed={egg.id} />
        <div className="min-w-0 flex-1">
          <h2 className="truncate font-semibold">
            {/* The link covers the card; the remove button sits above it. */}
            <Link href={`/games/${egg.id}`} className="outline-none after:absolute after:inset-0 after:rounded-2xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring/50">
              {egg.name}
            </Link>
          </h2>
          <p className="truncate text-sm text-muted-foreground">{egg.author}</p>
        </div>
      </div>
      <div className="flex flex-wrap gap-1.5">
        <OriginBadge origin={egg.origin} />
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
        {canManage && egg.origin !== "builtin" && (
          <Form action={deleteEgg} className="relative z-10 -my-1 shrink-0">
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
