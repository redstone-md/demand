import { readProperties, saveProperties, type PropertiesView, type ServerView } from "@volt/api";
import { useCallback, useEffect, useMemo, useState, type ComponentType } from "react";
import { useTranslations } from "use-intl";

import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { useUnsaved } from "@/components/servers/frame/unsaved";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { counts, EMPTY_DRAFT, invalidKeys, type Draft, type Saved } from "./draft";
import { EditorStates, SaveBar } from "./editor-chrome";
import { EditorProvider } from "./editor-context";
import { OtherTable } from "./other/other-table";
import { DiffDialog, RestartDialog } from "./save-dialogs";
import { SECTIONS, sectionOf, type SectionId } from "./schema";
import { SearchBox, SearchResults } from "./search";
import { AccessSection } from "./sections/access";
import { DistanceSection } from "./sections/distance";
import { ListingSection } from "./sections/listing";
import { NetworkSection } from "./sections/network";
import { PlaySection } from "./sections/play";
import { WorldSection } from "./sections/world";
import { useRestart } from "./use-restart";

const BODIES: Record<SectionId, ComponentType> = {
  listing: ListingSection,
  play: PlaySection,
  world: WorldSection,
  distance: DistanceSection,
  access: AccessSection,
  network: NetworkSection,
  other: OtherTable,
};

const toSaved = (view: PropertiesView): Saved => ({
  exists: view.exists,
  values: new Map(view.entries.map((entry) => [entry.key, entry.value])),
  hash: view.hash,
  icon: view.icon ?? undefined,
});

interface PropertiesEditorProps {
  server: ServerView;
  /** Keys the egg writes before every start. */
  managed: string[];
}

/** `server.properties` as sections of settings, edited as one draft and written after a look at the changes. */
export function PropertiesEditor({ server, managed }: PropertiesEditorProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("properties");
  const [saved, setSaved] = useState<Saved | null>(null);
  const [loadError, setLoadError] = useState<string>();
  const [draft, setDraft] = useState<Draft>(EMPTY_DRAFT);
  const [query, setQuery] = useState("");
  const [showErrors, setShowErrors] = useState(false);
  const [reviewing, setReviewing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string>();
  const [savedNotice, setSavedNotice] = useState(false);
  const [askRestart, setAskRestart] = useState(false);
  const restart = useRestart(server);
  const managedKeys = useMemo(() => new Set(managed), [managed]);
  const { sections, total } = counts(draft);
  useUnsaved(total > 0);

  const load = useCallback(async () => {
    setLoadError(undefined);
    try {
      setSaved(toSaved(await readProperties({ id: server.id })));
      setSaveError(undefined);
    } catch (error) {
      setSaved(null);
      setLoadError(actionMessage(error) ?? t("loadFailed"));
    }
  }, [server.id, t]);

  useEffect(() => {
    void load();
  }, [load]);

  if (!saved) return <EditorStates error={loadError} onRetry={load} />;

  const edit = (next: Draft) => {
    setDraft(next);
    setSavedNotice(false);
  };
  const invalid = invalidKeys(draft);
  const review = (show: (id: string) => void) => {
    if (invalid.length > 0) {
      setShowErrors(true);
      setQuery("");
      show(sectionOf(invalid[0]));
      return;
    }
    setSaveError(undefined);
    setReviewing(true);
  };
  const confirm = async () => {
    setSaving(true);
    setSaveError(undefined);
    try {
      await saveProperties({
        id: server.id,
        hash: saved.hash,
        changes: Object.entries(draft.changes).map(([key, value]) => ({ key, value })),
        removed: [...draft.removed],
        // The bytes alone; empty takes the icon away.
        icon: draft.icon === undefined ? null : (draft.icon?.split(",")[1] ?? ""),
      });
      setReviewing(false);
      setDraft(EMPTY_DRAFT);
      setShowErrors(false);
      setSavedNotice(true);
      if (restart.running) setAskRestart(true);
      await load();
    } catch (error) {
      setSaveError(actionMessage(error) ?? t("saveFailed"));
    } finally {
      setSaving(false);
    }
  };
  const searching = query.trim() !== "";
  return (
    <EditorProvider value={{ server, saved, draft, managed: managedKeys, showErrors, edit }}>
      <SettingsPanes
        bare
        label={t("sectionList")}
        name={`properties:${server.id}`}
        panes={SECTIONS.map(({ id, icon }) => ({ id, icon, label: t(`sections.${id}`), changes: sections[id] }))}
        tools={<SearchBox query={query} onQuery={setQuery} />}
        onOpen={() => setQuery("")}
      >
        {(open, show) => (
          <div className="flex min-h-0 flex-1 flex-col gap-3.5">
            {!saved.exists && <p className="shrink-0 rounded-xl border border-dashed px-4 py-3 text-sm text-muted-foreground">{t("missing")}</p>}
            {searching && (
              <Pane open bare>
                <SearchResults query={query} onOpen={show} />
              </Pane>
            )}
            {SECTIONS.map(({ id }) => {
              const Body = BODIES[id];
              return (
                <Pane key={id} bare open={!searching && id === open}>
                  <Body />
                </Pane>
              );
            })}
            <SaveBar
              total={total}
              saved={savedNotice}
              restarting={restart.restarting}
              error={reviewing ? undefined : saveError}
              invalid={showErrors && invalid.length > 0}
              onReset={() => {
                edit(EMPTY_DRAFT);
                setShowErrors(false);
              }}
              onSave={() => review(show)}
              onReload={load}
            />
          </div>
        )}
      </SettingsPanes>
      <DiffDialog open={reviewing} pending={saving} error={saveError} onConfirm={confirm} onCancel={() => setReviewing(false)} />
      <RestartDialog
        open={askRestart}
        onLater={() => setAskRestart(false)}
        onRestart={() => {
          setAskRestart(false);
          void restart.restart();
        }}
      />
    </EditorProvider>
  );
}
