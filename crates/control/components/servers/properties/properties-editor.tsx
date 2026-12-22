import { readProperties, saveProperties, type PropertiesView, type ServerView } from "@volt/api";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslations } from "use-intl";

import { useUnsaved } from "@/components/servers/frame/unsaved";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { counts, diff, EMPTY_DRAFT, invalidKeys, removeKey, restoreKey, setValue, valueOf, type Draft, type Saved } from "./draft";
import { MotdPreview } from "./motd-preview";
import { OtherTable } from "./other-table";
import { EditorStates, SaveBar } from "./editor-chrome";
import { PropertyGroup, type GroupContext } from "./property-group";
import { DiffDialog, RestartDialog } from "./save-dialogs";
import { GROUPS, TAB_IDS, tabOf, type TabId } from "./schema";
import { useRestart } from "./use-restart";

const toSaved = (view: PropertiesView): Saved => ({
  exists: view.exists,
  values: new Map(view.entries.map((entry) => [entry.key, entry.value])),
  hash: view.hash,
  icon: view.icon ?? undefined,
});

const toNumber = (text: string | undefined) => (text !== undefined && /^-?\d+$/.test(text.trim()) ? Number(text) : undefined);

interface PropertiesEditorProps {
  server: ServerView;
  /** Keys the egg writes before every start. */
  managed: string[];
}

/** `server.properties` as typed fields in sub-tabs, edited as a draft and written after a diff. */
export function PropertiesEditor({ server, managed }: PropertiesEditorProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("properties");
  const [saved, setSaved] = useState<Saved | null>(null);
  const [loadError, setLoadError] = useState<string>();
  const [draft, setDraft] = useState<Draft>(EMPTY_DRAFT);
  const [tab, setTab] = useState<TabId>("information");
  const [showErrors, setShowErrors] = useState(false);
  const [reviewing, setReviewing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string>();
  const [savedNotice, setSavedNotice] = useState(false);
  const [askRestart, setAskRestart] = useState(false);
  const restart = useRestart(server);
  const managedKeys = useMemo(() => new Set(managed), [managed]);
  const { tabs, total } = counts(draft);
  useUnsaved(total > 0);

  const load = useCallback(async () => {
    setLoadError(undefined);
    try {
      setSaved(toSaved(await readProperties({ id: server.id })));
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
  const value = (key: string) => valueOf(draft, saved, key);
  const warningFor = (key: string) => {
    if (key === "online-mode" && "online-mode" in draft.changes && value(key)?.trim().toLowerCase() !== "true") return t("warnings.onlineMode");
    if (key === "simulation-distance") {
      const [simulation, view] = [toNumber(value(key)), toNumber(value("view-distance"))];
      if (simulation !== undefined && view !== undefined && simulation > view) return t("warnings.simulation");
    }
    if (key === "server-port" && !managedKeys.has(key) && (toNumber(value(key)) ?? 1024) < 1024) return t("warnings.lowPort");
    return undefined;
  };
  const context: GroupContext = {
    saved,
    draft,
    managed: managedKeys,
    showErrors,
    onChange: (key, next) => edit(setValue(draft, saved, key, next)),
    warningFor,
    extraFor: (key) =>
      key === "motd" ? <MotdPreview name={server.name} motd={value("motd") ?? ""} maxPlayers={value("max-players") ?? ""} icon={saved.icon} /> : null,
  };

  const review = () => {
    const invalid = invalidKeys(draft);
    if (invalid.length > 0) {
      setShowErrors(true);
      setTab(tabOf(invalid[0]));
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
        changes: Object.entries(draft.changes).map(([key, next]) => ({ key, value: next })),
        removed: [...draft.removed],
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

  return (
    <div className="flex flex-col gap-4">
      {!saved.exists && <p className="rounded-xl border border-dashed px-4 py-3 text-sm text-muted-foreground">{t("missing")}</p>}
      <Tabs value={tab} onValueChange={(next) => setTab(next as TabId)} className="gap-4">
        <TabsList className="h-auto w-full justify-start overflow-x-auto @xl:w-fit">
          {TAB_IDS.map((id) => (
            <TabsTrigger key={id} value={id} className="flex-none gap-2 px-3 py-1.5">
              {t(`tabs.${id}`)}
              {tabs[id] > 0 && (
                <span className="rounded-full bg-primary px-1.5 text-[0.6875rem] leading-4 text-primary-foreground tabular-nums">
                  <span aria-hidden="true">{tabs[id]}</span>
                  <span className="sr-only">{t("tabChanges", { count: tabs[id] })}</span>
                </span>
              )}
            </TabsTrigger>
          ))}
        </TabsList>
        {TAB_IDS.map((id) => (
          <TabsContent key={id} value={id} className="flex flex-col gap-4">
            {id === "other" ? (
              <OtherTable
                saved={saved}
                draft={draft}
                managed={managedKeys}
                onSet={(key, next) => edit(setValue(draft, saved, key, next))}
                onRemove={(key) => edit(removeKey(draft, saved, key))}
                onRestore={(key) => edit(restoreKey(draft, key))}
              />
            ) : (
              GROUPS[id].map((group) => <PropertyGroup key={group.id} group={group} context={context} />)
            )}
          </TabsContent>
        ))}
      </Tabs>
      <SaveBar
        total={total}
        saved={savedNotice}
        restarting={restart.restarting}
        error={reviewing ? undefined : saveError}
        invalid={showErrors && invalidKeys(draft).length > 0}
        onReset={() => edit(EMPTY_DRAFT)}
        onSave={review}
        onReload={load}
      />
      <DiffDialog open={reviewing} lines={diff(draft, saved)} pending={saving} error={saveError} onConfirm={confirm} onCancel={() => setReviewing(false)} />
      <RestartDialog
        open={askRestart}
        onLater={() => setAskRestart(false)}
        onRestart={() => {
          setAskRestart(false);
          void restart.restart();
        }}
      />
    </div>
  );
}
