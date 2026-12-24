import type { Look, Post } from "@volt/api";
import { Link2, Newspaper } from "lucide-react";
import { useTranslations } from "use-intl";

import { presetBanner } from "@/components/games/presets";
import { inkOn } from "@/components/launcher/palettes";
import { cn } from "@/lib/utils";

/** The words of a post without its Markdown marks, for places that show a line or two. */
export const plain = (markdown: string) => markdown.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/^[#>\s-]+|[*_`~]{1,3}/gm, "");

/** The launcher's first page in small, painted with the look as it is edited. */
export function LauncherPreview({ look, news, servers, className }: { look: Look; news: Post[]; servers: string[]; className?: string }) {
  const t = useTranslations("launcher.studio.preview");
  const { background, surface, border, accent, text, muted } = look.palette;
  const tile = { background: surface, borderColor: border };
  const [first] = news;
  return (
    <figure data-reveal className={cn("grid min-w-0 content-start gap-2", className)}>
      <div aria-hidden="true" style={{ background, borderColor: border, color: text }} className="grid gap-2 overflow-hidden rounded-2xl border p-3 text-xs transition-colors duration-300 [&_*]:transition-colors [&_*]:duration-300">
        <div className="flex items-center justify-between gap-3 px-1 pb-1">
          <span className="truncate text-sm font-semibold">{look.name.trim() || "Demand"}</span>
          <span className="flex gap-1.5">
            {[0, 1, 2].map((dot) => (
              <span key={dot} className="size-2 rounded-full" style={{ background: border }} />
            ))}
          </span>
        </div>
        <div className="grid grid-cols-[minmax(0,1.7fr)_minmax(0,1fr)] gap-2">
          <div className="grid content-start gap-2">
            <div className="relative aspect-[16/9] overflow-hidden border" style={{ borderColor: border }}>
              <img src={presetBanner("cherry")} alt="" className="absolute inset-0 size-full object-cover" />
              <div className="absolute bottom-2 left-2 max-w-[80%] p-2.5" style={{ background: surface }}>
                <p className="flex items-center gap-1.5 text-[0.625rem]" style={{ color: muted }}>
                  <span className="size-1.5" style={{ background: accent }} /> {t("online")}
                </p>
                <p className="mt-0.5 truncate text-sm font-semibold">{servers[0] ?? t("server")}</p>
              </div>
            </div>
            <span className="grid h-10 place-items-center text-sm font-bold uppercase" style={{ background: accent, color: inkOn(accent) }}>
              {t("play")}
            </span>
          </div>
          <div className="grid min-w-0 content-start gap-2">
            <div className="grid gap-1 border p-2.5" style={tile}>
              <p className="flex items-center gap-1.5" style={{ color: muted }}>
                <Newspaper className="size-3" /> {t("news")}
              </p>
              <p className="line-clamp-2 font-medium">{first?.title ?? t("noNews")}</p>
              {first && (
                <p className="line-clamp-3 text-[0.625rem] leading-relaxed" style={{ color: muted }}>
                  {plain(first.body)}
                </p>
              )}
            </div>
            {look.links.length > 0 && (
              <ul className="border py-1" style={tile}>
                {look.links.map((link, index) => (
                  <li key={index} className="flex items-center gap-2 px-2.5 py-1.5" style={{ color: muted }}>
                    <Link2 className="size-3 shrink-0" /> <span className="truncate">{link.label || t("link")}</span>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </div>
      </div>
      <figcaption className="text-xs text-muted-foreground">{t("caption")}</figcaption>
    </figure>
  );
}
