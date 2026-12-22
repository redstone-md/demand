import { markSeen, type ChecklistView } from "@volt/api";
import { Check, CirclePlay, X } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useRouter } from "volt-rs/navigation";

import { BentoTile } from "@/components/app/bento-tile";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

const TASKS: { key: keyof ChecklistView; href: string }[] = [
  { key: "machine", href: "/machines/new" },
  { key: "backups", href: "/storage" },
  { key: "server", href: "/servers/new" },
  { key: "invited", href: "/team" },
];

/** What the setup left open, for whoever set the instance up; gone once all is done or it is closed. */
export function ChecklistTile({ done }: { done: ChecklistView }) {
  const t = useTranslations("setup.checklist");
  const router = useRouter();
  const close = async () => {
    await markSeen({ mark: "checklist" }).catch(() => undefined);
    router.refresh();
  };
  const finished = TASKS.filter(({ key }) => done[key]).length;
  return (
    <BentoTile
      tone="hero"
      title={t("title")}
      controls={
        <div className="flex items-center gap-1">
          <span className="mr-2 text-sm text-muted-foreground tabular-nums">{`${finished} / ${TASKS.length}`}</span>
          <Button asChild variant="ghost" size="sm">
            <Link href="/tour" aria-label={t("tour")}>
              <CirclePlay /> <span className="@max-lg:hidden">{t("tour")}</span>
            </Link>
          </Button>
          <Button type="button" variant="ghost" size="icon" className="size-8" onClick={close} aria-label={t("close")}>
            <X />
          </Button>
        </div>
      }
    >
      <ul className="grid gap-2.5 @xl:grid-cols-2 @4xl:grid-cols-4">
        {TASKS.map(({ key, href }) => (
          <li key={key} className={cn(done[key] && "max-@xl:hidden")}>
            <Link
              href={href}
              className={cn(
                "flex h-full items-center gap-3 rounded-xl border border-primary/30 bg-background/40 p-3 outline-none transition-colors hover:bg-background/70 focus-visible:ring-[3px] focus-visible:ring-ring/50",
                done[key] && "opacity-60",
              )}
            >
              <span className={cn("grid size-7 shrink-0 place-items-center rounded-full border border-primary/60", done[key] && "bg-primary text-primary-foreground")}>
                {done[key] && <Check className="size-4" aria-hidden="true" />}
              </span>
              <span className="min-w-0">
                <span className={cn("block text-sm font-medium", done[key] && "line-through")}>
                  {t(`${key}.title`)}
                  {done[key] && <span className="sr-only"> ({t("done")})</span>}
                </span>
                <span className="block text-xs text-muted-foreground">{t(`${key}.text`)}</span>
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </BentoTile>
  );
}
