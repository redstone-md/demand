import type { PageProps } from "@volt/api";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { NewServerForm } from "@/components/servers/server-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "New server" };

/** Step two of a new server: its settings for the chosen game, by category. */
export default function NewServerFormPage({ data }: PageProps<"/servers/new/[egg]">) {
  const t = useTranslations("servers.new");
  const { egg } = data;
  return (
    <div className="flex w-full max-w-5xl flex-col gap-6">
      <header className="overflow-hidden rounded-2xl border bg-card">
        <GameBanner name={egg.name} seed={egg.id} className="h-20 sm:h-24" />
        <div className="flex flex-wrap items-end gap-4 px-5 pb-5 sm:px-6">
          <GameIcon name={egg.name} seed={egg.id} className="-mt-8 size-16 rounded-2xl ring-4 ring-card" />
          <div className="min-w-0 flex-1 space-y-1">
            <h1 className="text-2xl font-semibold tracking-tight">{t("formTitle", { game: egg.name })}</h1>
            <p className="text-sm text-muted-foreground">{t("formLead")}</p>
          </div>
          <Button asChild variant="outline">
            <Link href="/servers/new">
              <ArrowLeft /> {t("change")}
            </Link>
          </Button>
          {egg.description && (
            <p className="line-clamp-2 basis-full text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
          )}
        </div>
      </header>
      <div className="rounded-2xl border bg-card p-5 sm:p-6">
        <NewServerForm egg={egg} memory={data.memory} />
      </div>
    </div>
  );
}
