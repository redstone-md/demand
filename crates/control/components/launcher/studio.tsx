import { launcherStudio, setLauncherLook, type Look, type Post, type StudioPage } from "@volt/api";
import { Link2, Newspaper, Palette as Paint, Users } from "lucide-react";
import { useCallback, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { LinksForm } from "@/components/launcher/links-form";
import { LookForm } from "@/components/launcher/look-form";
import { NewsPane } from "@/components/launcher/news-pane";
import { LauncherPreview } from "@/components/launcher/preview";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { PeopleCard } from "@/components/servers/launcher/people/people-card";
import { useNotify } from "@/components/servers/plugins/toasts";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

const CARD = "@container grid min-w-0 content-start rounded-2xl border bg-card p-5 @xl:p-6";

/** Everything about the launcher that all servers in it share. */
export function Studio({ initial }: { initial: StudioPage }) {
  const t = useTranslations("launcher.studio");
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [people, setPeople] = useState(initial.people);
  const [news, setNews] = useState<Post[]>(initial.news);
  const [saved, setSaved] = useState<Look>(initial.look);
  const [look, setLook] = useState<Look>(initial.look);
  const [pending, setPending] = useState(false);
  const changed = JSON.stringify(look) !== JSON.stringify(saved);

  const refresh = useCallback(async () => {
    try {
      setPeople((await launcherStudio()).people);
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    }
  }, [notify, actionMessage]);
  const save = async () => {
    setPending(true);
    try {
      const next = await setLauncherLook({ name: look.name, palette: look.palette, links: look.links.filter((link) => link.label.trim() || link.url.trim()) });
      setSaved(next);
      setLook(next);
      notify({ title: t("saved") });
    } catch (failure) {
      const message = ["name", "links", "palette"].map((field) => actionMessage(failure, field)).find(Boolean);
      notify({ title: message ?? actionMessage(failure) ?? "", variant: "destructive" });
    } finally {
      setPending(false);
    }
  };
  // Unsaved words and colours stay as they are.
  const keepPictures = ({ logoUrl, backgroundUrl }: Look) => {
    setSaved((before) => ({ ...before, logoUrl, backgroundUrl }));
    setLook((before) => ({ ...before, logoUrl, backgroundUrl }));
  };
  /** An editor with the launcher beside it, so every change shows at once. */
  const beside = (editor: ReactNode, form: boolean) => (
    <div className="grid gap-3.5 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
      {form ? (
        <form
          data-reveal
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
          className={cn(CARD, "gap-5")}
        >
          <fieldset disabled={pending} className="min-w-0">
            {editor}
          </fieldset>
          <div className={cn("sticky bottom-0 z-10 -mx-5 -mb-5 flex min-h-17 items-center justify-end gap-2 rounded-b-2xl px-5 py-4 @xl:-mx-6 @xl:-mb-6 @xl:px-6", changed && "border-t bg-card/95 backdrop-blur")}>
            {changed && (
              <>
                <Button type="button" variant="ghost" disabled={pending} onClick={() => setLook(saved)}>
                  {t("undo")}
                </Button>
                <Button type="submit" disabled={pending}>
                  {pending && <CubeSpinner />} {t("save")}
                </Button>
              </>
            )}
          </div>
        </form>
      ) : (
        <section data-reveal className={CARD}>
          {editor}
        </section>
      )}
      <LauncherPreview className={form ? "@max-3xl:order-first" : undefined} look={look} news={news} servers={initial.servers} />
    </div>
  );
  return (
    <SettingsPanes
      bare
      label={t("title")}
      name="launcher"
      panes={[
        { id: "players", label: t("panes.players"), icon: Users },
        { id: "look", label: t("panes.look"), icon: Paint },
        { id: "links", label: t("panes.links"), icon: Link2 },
        { id: "news", label: t("panes.news"), icon: Newspaper },
      ]}
    >
      {(open) => (
        <>
          <div hidden={open !== "players"} className={open === "players" ? "flex min-h-0 flex-1 flex-col" : undefined}>
            <PeopleCard people={people} address={initial.address} onChanged={refresh} />
          </div>
          <Pane bare open={open === "look"}>
            {beside(<LookForm look={look} onLook={setLook} onPictures={keepPictures} />, true)}
          </Pane>
          <Pane bare open={open === "links"}>
            {beside(<LinksForm links={look.links} onLinks={(links) => setLook({ ...look, links })} />, true)}
          </Pane>
          <Pane bare open={open === "news"}>
            {beside(<NewsPane news={news} onNews={setNews} />, false)}
          </Pane>
        </>
      )}
    </SettingsPanes>
  );
}
