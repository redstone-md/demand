import { Plus } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

import { Tile } from "../controls/tile";
import { fromInput, setValue, type Draft, type Saved } from "../draft";
import { useEditor } from "../editor-context";
import { FIELDS } from "../schema";
import { KeyRow } from "./key-row";

/** A key the Java reader would split differently is refused rather than escaped. */
const validKey = (key: string) => !/[\s=:]/.test(key);

/** Every key no section has a field for, alphabetically. */
export const otherKeys = (saved: Saved, draft: Draft) =>
  [...new Set([...saved.values.keys(), ...Object.keys(draft.changes)])].filter((key) => !FIELDS.has(key)).sort((a, b) => a.localeCompare(b));

/** The rest of the file as keys and values, with a row to add one. */
export function OtherTable() {
  const t = useTranslations("properties.other");
  const { draft, saved, edit } = useEditor();
  const [key, setKey] = useState("");
  const [value, setNewValue] = useState("");
  const keys = otherKeys(saved, draft);
  const candidate = key.trim();
  // A typed key added here would leave this list and change a field of another section unseen.
  const error = !candidate ? null : !validKey(candidate) ? t("badKey") : FIELDS.has(candidate) ? t("typedKey") : null;

  const add = (event: FormEvent) => {
    event.preventDefault();
    if (!candidate || error) return;
    edit(setValue(draft, saved, candidate, fromInput(value)));
    setKey("");
    setNewValue("");
  };
  return (
    <Tile title={t("title")} text={t("text")}>
      <form onSubmit={add} className="grid gap-2 rounded-xl border border-dashed p-2.5 @2xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)_auto]">
        <Input
          value={key}
          onChange={(event) => setKey(event.target.value)}
          placeholder={t("newKey")}
          aria-label={t("newKey")}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? "other-key-error" : undefined}
          autoCapitalize="off"
          spellCheck={false}
          className="h-8 font-mono md:text-xs"
        />
        <Input value={value} onChange={(event) => setNewValue(event.target.value)} placeholder={t("newValue")} aria-label={t("newValue")} spellCheck={false} className="h-8 font-mono md:text-xs" />
        <Button type="submit" size="sm" disabled={!candidate || error !== null}>
          <Plus /> {t("add")}
        </Button>
        {error && (
          <p id="other-key-error" role="alert" className="col-span-full text-xs text-danger">
            {error}
          </p>
        )}
      </form>
      {keys.length > 0 ? (
        <ul className="divide-y">{keys.map((name) => <KeyRow key={name} name={name} />)}</ul>
      ) : (
        <p className="py-6 text-center text-sm text-muted-foreground">{t("empty")}</p>
      )}
    </Tile>
  );
}
