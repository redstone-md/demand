import type { EditionView, GameEntry } from "@volt/api";
import { ArrowRight, Box, Hammer, Package, Plug, Sparkles, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { GameIcon } from "@/components/games/game-art";
import { Tilt } from "@/components/motion/tilt";
import { editionsEn } from "@/lib/i18n/messages/games/editions.en";
import { cn } from "@/lib/utils";

type Kind = EditionView["kind"];
type Software = keyof typeof editionsEn.software;

const KINDS: { id: Kind; icon: LucideIcon }[] = [
  { id: "vanilla", icon: Box },
  { id: "plugins", icon: Plug },
  { id: "mods", icon: Hammer },
  { id: "other", icon: Sparkles },
  { id: "packs", icon: Package },
];

const known = (software?: string | null): software is Software => !!software && software in editionsEn.software;

interface EditionPickerProps {
  game: GameEntry;
  href: (edition: EditionView) => string;
  /** Beside the name, such as "Imported". */
  badge?: (edition: EditionView) => ReactNode;
  /** A control over the card; it sits above the link. */
  corner?: (edition: EditionView) => ReactNode;
}

/** The server programs of one game in columns by what they add: nothing, plugins, mods; modpacks lie across below. */
export function EditionPicker({ game, href, badge, corner }: EditionPickerProps) {
  const t = useTranslations("games.editions");
  const shelves = KINDS.map((kind) => ({ ...kind, editions: game.editions.filter((edition) => edition.kind === kind.id) })).filter(
    ({ editions }) => editions.length > 0,
  );
  const columns = shelves.filter(({ id }) => id !== "packs").length;
  return (
    <div className={cn("grid gap-x-5 gap-y-7 @2xl:grid-cols-2", columns > 2 && "@5xl:grid-cols-4", columns === 3 && "@5xl:grid-cols-3")}>
      {shelves.map(({ id, icon: Icon, editions }) => (
        <section key={id} data-reveal className={cn("flex min-w-0 flex-col gap-3.5", id === "packs" && "col-span-full")}>
          <header className={cn("grid content-start gap-1", id !== "packs" && columns > 2 && "@5xl:min-h-21")}>
            <h3 className="flex items-center gap-2 text-base font-semibold">
              <Icon className="size-4 text-link" aria-hidden="true" />
              {t(`kinds.${id}.title`)}
            </h3>
            <p className="text-sm leading-snug text-muted-foreground">{t(`kinds.${id}.text`)}</p>
          </header>
          <ul className={cn("grid gap-2.5", id === "packs" && "gap-x-5 @2xl:grid-cols-2 @5xl:grid-cols-4")}>
            {editions.map((edition) => (
              <li key={edition.egg.id} className="min-w-0">
                <Tilt className="rounded-2xl">
                  <article className="group relative flex items-center gap-3 rounded-2xl border bg-muted/30 p-3 transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/60 hover:bg-primary/10">
                    <GameIcon name={edition.egg.name} seed={edition.egg.id} art={edition.egg.art} className="size-12" />
                    <div className="min-w-0 flex-1">
                      <h4 className="flex flex-wrap items-center gap-x-2 gap-y-1 leading-tight font-semibold">
                        <Link href={href(edition)} className="outline-none after:absolute after:inset-0">
                          {edition.label}
                        </Link>
                        {badge?.(edition)}
                      </h4>
                      <p className="mt-1 line-clamp-3 text-xs leading-snug text-muted-foreground">
                        {known(edition.software) ? t(`software.${edition.software}`) : edition.egg.description || edition.egg.author}
                      </p>
                    </div>
                    {corner?.(edition) ?? (
                      <ArrowRight
                        className="size-4 shrink-0 text-muted-foreground transition-transform @5xl:hidden group-hover:translate-x-0.5 motion-reduce:transition-none"
                        aria-hidden="true"
                      />
                    )}
                  </article>
                </Tilt>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
