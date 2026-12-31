import type { Look, Post } from "@volt/api";
import { ChevronRight, Link2, Settings } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { inkOn } from "@/components/launcher/palettes";
import { AIR, cardOf, sceneIsle } from "@/components/launcher/scenes";
import { cn } from "@/lib/utils";

import type { PreviewServer } from ".";

/** The launcher's ways to show its home page; every player picks one. Sizes are shares of the window's width. */
export const LOOKS = ["panorama", "shelf", "island", "library"] as const;
export type LookName = (typeof LOOKS)[number];

interface LookProps {
  look: Look;
  news?: Post;
  servers: PreviewServer[];
}

const shade = "absolute inset-0 bg-linear-to-t from-black/75 via-black/20 to-transparent";

/** What stands behind the first server: its own banner, else the place's wallpaper, else its landscape. */
const behind = ({ look, servers }: LookProps) => servers[0].backdrop.bannerUrl ?? look.backgroundUrl ?? cardOf(servers[0].backdrop);

function Bar({ look }: { look: Look }) {
  return (
    <div className="relative flex items-center gap-[1.2cqw] px-[2.6cqw] py-[2cqw] text-[2cqw]">
      {look.logoUrl && <img src={look.logoUrl} alt="" className="size-[3.2cqw] object-contain" />}
      <span className="min-w-0 flex-1 truncate font-bold">{look.name.trim() || "Demand"}</span>
      {look.links.slice(0, 4).map((link, index) => (
        <span key={index} className="grid size-[3.6cqw] shrink-0 place-items-center rounded-full bg-black/35">
          <Link2 className="size-[1.8cqw]" />
        </span>
      ))}
      <span className="grid size-[3.6cqw] shrink-0 place-items-center rounded-full bg-black/35">
        <Settings className="size-[1.8cqw]" />
      </span>
    </div>
  );
}

function Play({ look, className }: { look: Look; className?: string }) {
  const t = useTranslations("launcher.studio.preview");
  const { accent } = look.palette;
  return (
    <span className={cn("grid h-[7cqw] w-[24cqw] shrink-0 place-items-center rounded-[1.6cqw] text-[2.6cqw] font-black uppercase", className)} style={{ background: accent, color: inkOn(accent) }}>
      {t("play")}
    </span>
  );
}

function News({ look, news, className }: { look: Look; news?: Post; className?: string }) {
  const t = useTranslations("launcher.studio.preview");
  const { surface, border, text, muted } = look.palette;
  return (
    <span className={cn("flex min-w-0 items-center gap-[1.4cqw] rounded-[1.6cqw] border p-[1.4cqw]", className)} style={{ background: surface, borderColor: border, color: text }}>
      {news?.imageUrl && <img src={news.imageUrl} alt="" className="h-[4.6cqw] w-[7cqw] shrink-0 rounded-[0.9cqw] object-cover" />}
      <span className="grid min-w-0 flex-1">
        <span className="text-[1.5cqw]" style={{ color: muted }}>
          {t("news")}
        </span>
        <span className="truncate text-[1.8cqw] font-semibold">{news?.title ?? t("noNews")}</span>
      </span>
      <ChevronRight className="size-[2.2cqw] shrink-0" style={{ color: muted }} />
    </span>
  );
}

function Online() {
  const t = useTranslations("launcher.studio.preview");
  return (
    <span className="flex w-fit items-center gap-[0.8cqw] rounded-full bg-black/45 px-[1.4cqw] py-[0.5cqw] text-[1.6cqw] font-medium">
      <span className="size-[0.9cqw] rounded-full bg-[#3ddc74]" /> {t("online")}
    </span>
  );
}

const Name = ({ children, className }: { children: ReactNode; className?: string }) => (
  <p className={cn("truncate pb-[0.4cqw] text-[7.5cqw] leading-[1.1] font-black tracking-tight", className)}>{children}</p>
);

function Panorama(props: LookProps) {
  const { look, news, servers } = props;
  return (
    <>
      <img src={behind(props)} alt="" data-far="" className="absolute inset-0 size-full object-cover" />
      <span className="absolute inset-0 bg-linear-to-r from-black/55 to-transparent" />
      <span className={shade} />
      <Bar look={look} />
      <div className="relative mt-auto grid gap-[1.6cqw] p-[2.6cqw] pt-0">
        <Online />
        <Name>{servers[0].name}</Name>
        <div className="flex items-end justify-between gap-[2cqw]">
          <Play look={look} />
          <News look={look} news={news} className="w-[32cqw]" />
        </div>
        {servers.length > 1 && (
          <div className="flex gap-[1.2cqw]">
            {servers.slice(0, 5).map((server, index) => (
              <span key={server.id} className="relative h-[10cqw] w-[17.5cqw] overflow-hidden rounded-[1.6cqw] border-[0.3cqw]" style={{ borderColor: index === 0 ? look.palette.accent : "transparent" }}>
                <img src={cardOf(server.backdrop)} alt="" className="absolute inset-0 size-full object-cover" />
                <span className={shade} />
                <span className="absolute inset-x-[1.2cqw] bottom-[0.8cqw] truncate text-[1.6cqw] font-bold">{server.name}</span>
              </span>
            ))}
          </div>
        )}
      </div>
    </>
  );
}

function Shelf(props: LookProps) {
  const { look, news, servers } = props;
  const others = servers.slice(1, 5);
  return (
    <>
      <img src={behind(props)} alt="" className="absolute inset-0 size-full scale-125 object-cover blur-2xl brightness-50" />
      <Bar look={look} />
      <div className="relative flex min-h-0 flex-1 gap-[1.2cqw] p-[2.6cqw] pt-0">
        <div className="relative flex min-w-0 flex-1 flex-col justify-between overflow-hidden rounded-[2cqw] p-[2cqw]">
          <img src={behind(props)} alt="" data-far="" className="absolute inset-0 size-full object-cover" />
          <span className={shade} />
          <News look={look} news={news} className="relative w-[32cqw] self-end" />
          <div className="relative grid min-w-0 gap-[1.4cqw]">
            <Online />
            <Name>{servers[0].name}</Name>
            <Play look={look} />
          </div>
        </div>
        {others.map((server) => (
          <span key={server.id} className="relative w-[10cqw] shrink-0 overflow-hidden rounded-[2cqw]">
            <img src={cardOf(server.backdrop)} alt="" className="absolute inset-0 size-full object-cover" />
            <span className={shade} />
            <span className="absolute inset-x-[1.2cqw] bottom-[1.4cqw] line-clamp-2 text-[1.6cqw] font-bold break-words">{server.name}</span>
          </span>
        ))}
      </div>
    </>
  );
}

function Island({ look, news, servers }: LookProps) {
  const [{ name, backdrop }] = servers;
  const [top, bottom] = AIR[backdrop.scene];
  return (
    <>
      <span className="absolute inset-0" style={{ background: `linear-gradient(${top}, ${bottom})` }} />
      <Bar look={look} />
      <Name className="relative px-[2.6cqw] text-center text-[13cqw] leading-none">{name}</Name>
      <img src={sceneIsle(backdrop.scene)} alt="" data-far="" className="absolute top-[52%] left-1/2 h-[62%] -translate-x-1/2 -translate-y-1/2 object-contain" />
      <div className="relative mt-auto grid grid-cols-[1fr_auto_1fr] items-end gap-[2cqw] p-[2.6cqw]">
        <Online />
        <Play look={look} />
        <News look={look} news={news} />
      </div>
    </>
  );
}

function Library(props: LookProps) {
  const { look, news, servers } = props;
  const { surface, text, muted } = look.palette;
  return (
    <div className="flex min-h-0 flex-1 flex-col" style={{ color: text }}>
      <Bar look={look} />
      <div className="flex min-h-0 flex-1 gap-[2cqw] p-[2.6cqw] pt-0">
        <div className="grid w-[24cqw] shrink-0 content-start gap-[0.6cqw]">
          {servers.slice(0, 6).map((server, index) => (
            <span key={server.id} className="flex min-w-0 items-center gap-[1.2cqw] rounded-[1.4cqw] p-[0.9cqw]" style={index === 0 ? { background: surface } : { color: muted }}>
              <img src={cardOf(server.backdrop)} alt="" className="size-[4.6cqw] shrink-0 rounded-[1cqw] object-cover" />
              <span className="truncate text-[1.7cqw] font-semibold">{server.name}</span>
            </span>
          ))}
        </div>
        <div className="flex min-w-0 flex-1 flex-col gap-[1.2cqw]">
          <div className="relative flex min-h-0 flex-1 flex-col justify-end gap-[1.2cqw] overflow-hidden rounded-[2cqw] p-[2.4cqw] text-white">
            <img src={behind(props)} alt="" data-far="" className="absolute inset-0 size-full object-cover" />
            <span className={shade} />
            <div className="relative grid min-w-0 gap-[1cqw]">
              <Online />
              <Name>{servers[0].name}</Name>
            </div>
          </div>
          <div className="flex gap-[1.2cqw]">
            <News look={look} news={news} className="flex-1" />
            <Play look={look} />
          </div>
        </div>
      </div>
    </div>
  );
}

export const LOOK_VIEWS = { panorama: Panorama, shelf: Shelf, island: Island, library: Library };
