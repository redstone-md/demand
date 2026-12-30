import { readPluginSettings, savePluginSettings, type PluginSettings } from "@volt/api";
import { useCallback, useEffect, useState } from "react";

import { keyOf } from "@/components/servers/plugins/settings/sections";
import { useNotify } from "@/components/servers/plugins/toasts";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

export type Mode = "form" | "text";

/** The settings file of one plugin with what was changed in it, by value or as a whole. */
export function usePluginSettings(serverId: string, file: string, title: string) {
  const actionMessage = useActionMessage();
  const serverText = useServerText();
  const notify = useNotify();
  const [loaded, setLoaded] = useState<PluginSettings>();
  const [error, setError] = useState<string>();
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [mode, setMode] = useState<Mode>("form");
  const [values, setValues] = useState<Map<string, string>>(new Map());
  const [text, setText] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError(undefined);
    try {
      const next = await readPluginSettings({ id: serverId, file });
      setLoaded(next);
      setText(next.text ?? "");
      setValues(new Map());
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setLoading(false);
    }
  }, [actionMessage, file, serverId]);
  useEffect(() => {
    void load();
    // Only another plugin loads anew: a change of the message function must not drop what was typed.
  }, [file, serverId]);

  const fields = loaded?.fields ?? undefined;
  const shown: Mode = fields ? mode : "text";
  const set = (path: string[], value: string, original: string) =>
    setValues((current) => {
      const next = new Map(current);
      if (value === original) next.delete(keyOf(path));
      else next.set(keyOf(path), value);
      return next;
    });
  const reset = () => {
    setValues(new Map());
    setText(loaded?.text ?? "");
    setError(undefined);
  };

  const save = async () => {
    if (!loaded) return;
    setSaving(true);
    setError(undefined);
    try {
      const changes = [...values].map(([key, value]) => ({ path: JSON.parse(key) as string[], value }));
      const edit = shown === "text" ? { text, changes: [] } : { changes };
      const { message } = await savePluginSettings({ id: serverId, file, hash: loaded.hash, ...edit });
      notify({ title, description: serverText(message) });
      await load();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setSaving(false);
    }
  };

  return {
    loaded,
    fields,
    error,
    loading,
    saving,
    mode: shown,
    /** The other view shows the file as it is stored, so it opens only without changes. */
    choose: (next: Mode) => {
      if (!dirty(shown)) setMode(next);
    },
    valueOf: (path: string[], original: string) => values.get(keyOf(path)) ?? original,
    set,
    text,
    setText,
    changes: shown === "form" ? values.size : Number(dirty("text")),
    reset,
    save,
    load,
  };

  function dirty(view: Mode): boolean {
    return view === "form" ? values.size > 0 : text !== (loaded?.text ?? "");
  }
}
