import { duplicateEgg, type PageProps } from "@volt/api";
import { Container, Copy, Info, Pencil, Plus, SlidersHorizontal, SquareTerminal } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { TileEmpty } from "@/components/app/bento-tile";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { FactList } from "@/components/app/fact-list";
import { BannerHeader } from "@/components/games/banner-header";
import { OriginBadge } from "@/components/games/origin-badge";
import { VariableList } from "@/components/games/variable-list";
import { useWords } from "@/components/games/words";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Game" };

/** One egg: what it runs and asks for, with copy and edit for admins and a shortcut to a new server. */
export default function GamePage({ data }: PageProps<"/games/[id]">) {
  const t = useTranslations("games.detail");
  const locale = useLocale();
  const words = useWords();
  const { egg, canManage } = data;
  const { summary } = egg;
  const updated = new Date(summary.updatedAt * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });
  const actions = (
    <>
      <Button asChild>
        <Link href={`/servers/new/${encodeURIComponent(summary.id)}`}>
          <Plus /> {t("newServer")}
        </Link>
      </Button>
      {canManage && (
        <Form action={duplicateEgg}>
          <input type="hidden" name="id" value={summary.id} />
          <Button type="submit" variant="outline">
            <Copy /> {t("duplicate")}
          </Button>
        </Form>
      )}
      {canManage && summary.origin !== "builtin" && (
        <Button asChild variant="outline">
          <Link href={`/games/${summary.id}/edit`}>
            <Pencil /> {t("edit")}
          </Link>
        </Button>
      )}
    </>
  );
  const details = [
    [t("format"), summary.format],
    [t("author"), summary.author],
    [t("updated"), updated],
  ];
  return (
    <Page fill>
      <BannerHeader
        game={{ name: summary.name, seed: summary.id, art: summary.art }}
        title={summary.name}
        subtitle={summary.author}
        badges={<OriginBadge origin={summary.origin} />}
        actions={actions}
      >
        <div className="flex flex-col gap-4 pt-1 pb-5">
          {egg.about.en && (
            <p className="line-clamp-3 max-w-3xl text-sm leading-relaxed text-muted-foreground">{words(egg.about)}</p>
          )}
          <FactList
            facts={[
              { id: "variables", icon: SlidersHorizontal, label: t("variables"), value: String(egg.variables.length) },
              { id: "images", icon: Container, label: t("images"), value: String(egg.images.length) },
              ...summary.tags.slice(0, 3).map((tag) => ({ id: `tag:${tag}`, label: t("tag"), value: tag })),
            ]}
          />
        </div>
      </BannerHeader>
      <SettingsPanes
        label={summary.name}
        name="game"
        panes={[
          { id: "variables", label: t("variablesTitle"), icon: SlidersHorizontal },
          { id: "startup", label: t("startup"), icon: SquareTerminal },
          { id: "images", label: t("imagesTitle"), icon: Container },
          { id: "details", label: t("details"), icon: Info },
        ]}
      >
        {(open) => (
          <>
            <Pane open={open === "variables"}>
              {egg.variables.length > 0 ? <VariableList variables={egg.variables} /> : <TileEmpty>{t("noVariables")}</TileEmpty>}
            </Pane>
            <Pane open={open === "startup"}>
              <div className="grid gap-4">
                {egg.startup.map((command) => (
                  <div key={command.label} className="grid gap-1.5">
                    {egg.startup.length > 1 && <span className="text-xs text-muted-foreground">{command.label}</span>}
                    <pre className="rounded-lg border bg-muted/40 p-3 font-mono text-xs leading-relaxed whitespace-pre-wrap break-all">
                      {command.command}
                    </pre>
                  </div>
                ))}
              </div>
            </Pane>
            <Pane open={open === "images"}>
              <ul className="grid gap-2.5">
                {egg.images.map((image, index) => (
                  <li key={image.reference} className="min-w-0">
                    <div className="flex items-center gap-2 text-sm font-medium">
                      {image.label}
                      {index === 0 && <Badge variant="secondary">{t("defaultImage")}</Badge>}
                    </div>
                    <p className="truncate font-mono text-xs text-muted-foreground" title={image.reference}>
                      {image.reference}
                    </p>
                  </li>
                ))}
              </ul>
            </Pane>
            <Pane open={open === "details"}>
              <div className="grid max-w-xl gap-4">
                <dl className="grid gap-2.5 text-sm">
                  {details.map(([label, value]) => (
                    <div key={label} className="flex justify-between gap-3">
                      <dt className="text-muted-foreground">{label}</dt>
                      <dd className="min-w-0 truncate text-right font-medium" title={value}>
                        {value}
                      </dd>
                    </div>
                  ))}
                </dl>
                {summary.origin === "builtin" && <TileEmpty>{t("builtinText")}</TileEmpty>}
                {summary.origin === "copy" && <TileEmpty>{t("copyText")}</TileEmpty>}
              </div>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
