import { setServerArt, type ServerView } from "@volt/api";
import { Check, LoaderCircle, Upload } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useAction } from "volt-rs/actions";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { PRESETS, presetBanner, presetIcon } from "@/components/games/presets";
import { formatBytes } from "@/components/machines/format";
import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

/** The panel's own limits, checked here first so a large picture is not sent for nothing. */
const LIMIT = { banner: 4 * 1024 * 1024, icon: 1024 * 1024 };

/** The pictures a slot can take, as tiles: a click applies one at once. */
export function ArtPicker({ server, slot }: { server: ServerView; slot: "banner" | "icon" }) {
  const t = useTranslations("servers.art");
  const text = useServerText();
  const save = useAction(setServerArt, { refresh: true });
  const picker = useRef<HTMLInputElement>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const banner = slot === "banner";
  const custom = banner ? server.art.customBanner : server.art.customIcon;
  const chosen = banner ? server.art.bannerPreset : server.art.iconPreset;
  const game = { name: server.eggName, seed: server.eggId };

  const apply = async (choice: { preset?: string; file?: File; reset?: boolean }) => {
    setNotice(null);
    try {
      await save.run({ id: server.id, slot, ...choice });
    } catch (error) {
      setNotice(error instanceof Error ? text(error.message) : String(error));
    }
  };
  const upload = (file: File | undefined) => {
    if (picker.current) picker.current.value = "";
    if (!file) return;
    if (file.size > LIMIT[slot]) setNotice(t("tooLarge", { limit: formatBytes(LIMIT[slot], 0) }));
    else void apply({ file });
  };

  const shape = banner ? "aspect-[5/2]" : "aspect-square";
  const tile = (key: string, label: string, active: boolean, onPick: () => void, picture: ReactNode) => (
    <li key={key} className="min-w-0">
      <button
        type="button"
        aria-pressed={active}
        disabled={save.pending}
        onClick={onPick}
        className="group grid w-full gap-1.5 text-left text-xs font-medium focus-visible:outline-none disabled:opacity-60"
      >
        <span
          className={cn(
            "relative block overflow-hidden rounded-xl border bg-muted ring-offset-2 ring-offset-background transition-shadow group-hover:ring-2 group-hover:ring-border group-focus-visible:ring-[3px] group-focus-visible:ring-ring/50",
            shape,
            active && "ring-2 ring-link group-hover:ring-link",
          )}
        >
          {picture}
          {active && (
            <span className="absolute top-1.5 right-1.5 grid size-5 place-items-center rounded-full bg-primary text-primary-foreground">
              <Check className="size-3" aria-hidden="true" />
            </span>
          )}
        </span>
        <span className="truncate text-muted-foreground group-aria-pressed:text-foreground">{label}</span>
      </button>
    </li>
  );
  return (
    <div className="grid gap-3">
      <ul className={cn("grid gap-3", banner ? "grid-cols-2 sm:grid-cols-3" : "grid-cols-3 sm:grid-cols-6")}>
        {tile(
          "default",
          t("default"),
          !custom && !chosen,
          () => void apply({ reset: true }),
          banner ? <GameBanner {...game} className="size-full" /> : <GameIcon {...game} className="size-full rounded-none" />,
        )}
        {PRESETS.map((preset) =>
          tile(
            preset,
            t(`presets.${preset}`),
            chosen === preset && !custom,
            () => void apply({ preset }),
            <img
              src={banner ? presetBanner(preset) : presetIcon(preset)}
              alt=""
              loading="lazy"
              className={banner ? "size-full object-cover" : "size-full object-contain p-[12%]"}
            />,
          ),
        )}
        {tile(
          "own",
          t("own"),
          custom,
          () => picker.current?.click(),
          custom && (banner ? server.art.bannerUrl : server.art.iconUrl) ? (
            <img src={(banner ? server.art.bannerUrl : server.art.iconUrl) ?? ""} alt="" className="size-full object-cover" />
          ) : (
            <span className="grid size-full place-items-center text-muted-foreground">
              {save.pending ? <LoaderCircle className="size-5 animate-spin" aria-hidden="true" /> : <Upload className="size-5" aria-hidden="true" />}
            </span>
          ),
        )}
      </ul>
      <input
        ref={picker}
        type="file"
        accept="image/png,image/jpeg,image/webp"
        className="hidden"
        tabIndex={-1}
        aria-hidden="true"
        onChange={(event) => upload(event.target.files?.[0])}
      />
      <p role={notice ? "alert" : undefined} className={cn("text-xs", notice ? "text-danger" : "text-muted-foreground")}>
        {notice ?? t(banner ? "bannerHint" : "iconHint", { limit: formatBytes(LIMIT[slot], 0) })}
      </p>
    </div>
  );
}
