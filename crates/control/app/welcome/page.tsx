import { markSeen, type Capability, type PageProps } from "@volt/api";
import { ArrowRight, Copy, Moon, Play, Sparkles, type LucideIcon } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { GameIcon } from "@/components/games/game-art";
import { Frame } from "@/components/setup/frame";
import { Glass } from "@/components/setup/stage/cards";
import { TopBar } from "@/components/setup/top-bar";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Welcome" };

/** Rights beyond playing, in the words of someone who never ran a server. */
const RIGHTS: [Capability, "console" | "files" | "backups" | "settings" | "create"][] = [
  ["server.console", "console"],
  ["server.files", "files"],
  ["server.backups", "backups"],
  ["server.settings", "settings"],
  ["server.create_delete", "create"],
];

/** The first page of an invited member, once: who shares what, and the little there is to know. */
export default function WelcomePage({ data }: PageProps<"/welcome">) {
  const t = useTranslations("setup.welcome");
  const locale = useLocale();
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const { viewer, hosts, capabilities, servers } = data;
  const host = new Intl.ListFormat(locale).format(hosts);
  const rights = RIGHTS.filter(([capability]) => capabilities.includes(capability)).map(([, key]) => t(`rights.${key}`));
  const facts: [LucideIcon, string][] = [
    [Moon, t("sleep")],
    [Play, capabilities.includes("server.power") || !host ? t("power") : t("noPower", { host })],
    [Copy, t("address")],
  ];
  if (rights.length > 0) facts.push([Sparkles, `${t("can")} ${new Intl.ListFormat(locale).format(rights)}.`]);
  const leave = async () => {
    setBusy(true);
    await markSeen({ mark: "welcome" }).catch(() => undefined);
    router.push("/servers");
  };
  return (
    <Frame
      id="welcome"
      title={t("title", { name: viewer.name })}
      text={host ? t("text", { host }) : t("textNone")}
      header={<TopBar />}
      scene={{ picture: "cherry", state: "online" }}
      stage={
        servers.length > 0 && (
          <Glass className="max-w-sm">
            <p className="text-sm text-white/70 max-@4xl/setup:sr-only">{t("servers")}</p>
            <ul className="grid gap-3 @4xl/setup:mt-4">
              {servers.map((server, index) => (
                <li key={server.id} className={index > 0 ? "flex items-center gap-3 max-@4xl/setup:hidden" : "flex items-center gap-3"}>
                  <GameIcon name={server.eggName} seed={server.eggId} art={server.art} />
                  <span className="min-w-0">
                    <span className="block truncate font-medium">{server.name}</span>
                    <span className="block truncate text-sm text-white/70">{server.game}</span>
                  </span>
                </li>
              ))}
            </ul>
          </Glass>
        )
      }
      footer={
        <Button size="lg" pending={busy} onClick={leave} className="ml-auto h-11 @max-md/setup:flex-1">
          {t("submit")} <ArrowRight />
        </Button>
      }
    >
      <section data-part="" aria-label={t("howTitle")}>
        <ul className="grid gap-3">
          {facts.map(([Icon, text]) => (
            <li key={text} className="flex items-center gap-4 rounded-2xl border bg-card p-4">
              <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-primary/20 text-link">
                <Icon className="size-5" aria-hidden="true" />
              </span>
              <span className="leading-snug">{text}</span>
            </li>
          ))}
        </ul>
      </section>
    </Frame>
  );
}
