import { FileCog, Search } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { keyLabel, matching, sections } from "@/components/servers/plugins/settings/sections";
import { SettingRow } from "@/components/servers/plugins/settings/setting-row";
import type { Mode, usePluginSettings } from "@/components/servers/plugins/settings/use-plugin-settings";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { useServerText } from "@/lib/i18n/server-text";

/** Below this many settings a search field is only in the way. */
const SEARCH_FROM = 8;

/** A plugin's settings as a form by the file's groups, or as text, with the bar that saves them. */
export function SettingsEditor({ settings }: { settings: ReturnType<typeof usePluginSettings> }) {
  const t = useTranslations("plugins.sheet");
  const serverText = useServerText();
  const [query, setQuery] = useState("");
  const { loaded, fields, mode, changes } = settings;
  const all = useMemo(() => sections(fields ?? []), [fields]);
  const shown = useMemo(() => matching(all, query), [all, query]);
  const count = all.reduce((sum, section) => sum + section.fields.length, 0);
  const reload = () => {
    if (changes === 0 || window.confirm(t("discard"))) void settings.load();
  };
  const error = settings.error && (
    <p role="alert" className="text-sm text-danger">
      {serverText(settings.error)}
    </p>
  );

  if (!loaded) {
    return (
      <div className="flex flex-col items-start gap-3 p-5 text-sm">
        {error || (
          <p role="status" className="flex items-center gap-2 text-muted-foreground">
            <CubeSpinner /> {t("loading")}
          </p>
        )}
        {error && (
          <Button size="sm" variant="outline" onClick={() => void settings.load()}>
            {t("reload")}
          </Button>
        )}
      </div>
    );
  }
  if (loaded.text == null) {
    return (
      <Empty className="py-12">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileCog />
          </EmptyMedia>
          <EmptyTitle>{t("noFile")}</EmptyTitle>
          <EmptyDescription>{t("noFileText")}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button variant="outline" disabled={settings.loading} onClick={() => void settings.load()}>
            {settings.loading && <CubeSpinner />} {t("reload")}
          </Button>
        </EmptyContent>
      </Empty>
    );
  }
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-2 border-b px-5 py-3">
        {mode === "form" && count >= SEARCH_FROM ? (
          <div className="relative min-w-0 flex-1">
            <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
            <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search")} aria-label={t("search")} className="pl-8" />
          </div>
        ) : (
          <p className="min-w-0 flex-1 truncate font-mono text-xs text-muted-foreground" title={loaded.path}>
            {loaded.path}
          </p>
        )}
        {fields && (
          <div role="group" aria-label={t("mode")} className="flex rounded-md border p-0.5">
            {(["form", "text"] as Mode[]).map((name) => (
              <Button
                key={name}
                size="sm"
                variant={mode === name ? "secondary" : "ghost"}
                className="h-7"
                aria-pressed={mode === name}
                disabled={mode !== name && changes > 0}
                onClick={() => settings.choose(name)}
              >
                {t(name)}
              </Button>
            ))}
          </div>
        )}
      </div>
      {/* What is typed meanwhile would be lost when the file is loaded. */}
      <fieldset disabled={settings.saving || settings.loading} className="@container min-h-0 min-w-0 flex-1 overflow-y-auto px-5">
        {!fields && <p className="pt-4 text-sm text-muted-foreground">{t("onlyText")}</p>}
        {mode === "text" ? (
          <Textarea
            value={settings.text}
            onChange={(event) => settings.setText(event.target.value)}
            aria-label={loaded.path}
            className="my-4 min-h-80 resize-none font-mono text-xs md:text-xs"
            spellCheck={false}
          />
        ) : shown.length === 0 ? (
          <p className="py-10 text-center text-sm text-muted-foreground">{count === 0 ? t("empty") : t("noMatch")}</p>
        ) : (
          shown.map((section) => (
            <section key={section.key} className="pt-5 pb-2">
              {(section.path.length > 0 || all.length > 1) && (
                <h3 className="border-b pb-2 text-sm font-semibold break-words">
                  {section.path.length > 0 ? section.labels.join(" › ") : t("general")}
                </h3>
              )}
              <div className="divide-y">
                {section.fields.map((field) => (
                  <SettingRow
                    key={field.path.join("\n")}
                    field={field}
                    label={keyLabel(field.path[field.path.length - 1], section.rows)}
                    value={settings.valueOf(field.path, field.value)}
                    onChange={(value) => settings.set(field.path, value, field.value)}
                  />
                ))}
              </div>
            </section>
          ))
        )}
      </fieldset>
      {(changes > 0 || error) && (
        <footer className="flex flex-col gap-2 border-t bg-card px-5 py-3">
          {error}
          <div className="flex items-center gap-2">
            <p role="status" className="min-w-0 flex-1 truncate text-sm text-muted-foreground">
              {changes > 0 && (mode === "text" ? t("textChanged") : t("changed", { count: changes }))}
            </p>
            {error ? (
              <Button variant="outline" size="sm" disabled={settings.saving || settings.loading} onClick={reload}>
                {settings.loading && <CubeSpinner />} {t("reload")}
              </Button>
            ) : (
              <Button variant="ghost" size="sm" disabled={settings.saving || settings.loading} onClick={settings.reset}>
                {t("reset")}
              </Button>
            )}
            <Button size="sm" disabled={settings.saving || settings.loading || changes === 0} onClick={() => void settings.save()}>
              {settings.saving && <CubeSpinner />} {settings.saving ? t("saving") : t("save")}
            </Button>
          </div>
        </footer>
      )}
    </div>
  );
}
