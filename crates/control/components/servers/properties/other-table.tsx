import { Eye, EyeOff, Lock, Plus, RotateCcw, Search, Trash2 } from "lucide-react";
import { useState, type KeyboardEvent } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useIsMobile } from "@/hooks/use-mobile";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";

import { fromInput, isChanged, toInput, valueOf, type Draft, type Saved } from "./draft";
import { FIELDS, isSecret } from "./schema";

interface OtherTableProps {
  saved: Saved;
  draft: Draft;
  managed: ReadonlySet<string>;
  onSet: (key: string, value: string) => void;
  onRemove: (key: string) => void;
  onRestore: (key: string) => void;
}

/** A key the Java reader would split differently is refused rather than escaped. */
const validKey = (key: string) => key.length > 0 && !/[\s=:]/.test(key);

function ValueInput({ name, value, secret, disabled, onChange }: { name: string; value: string; secret: boolean; disabled: boolean; onChange: (value: string) => void }) {
  const t = useTranslations("properties");
  const [revealed, setRevealed] = useState(false);
  return (
    <div className="flex gap-1.5">
      <Input
        aria-label={t("other.valueOf", { key: name })}
        type={secret && !revealed ? "password" : "text"}
        autoComplete="off"
        value={toInput(value)}
        disabled={disabled}
        onChange={(event) => onChange(fromInput(event.target.value))}
        className="h-8 font-mono text-xs md:text-xs"
      />
      {secret && (
        <Button type="button" variant="ghost" size="icon" className="size-8" onClick={() => setRevealed(!revealed)} aria-label={t(revealed ? "hide" : "reveal")}>
          {revealed ? <EyeOff /> : <Eye />}
        </Button>
      )}
    </div>
  );
}

/** Every key no typed group covers, alphabetically, as editable key/value rows with an add row on top. */
export function OtherTable({ saved, draft, managed, onSet, onRemove, onRestore }: OtherTableProps) {
  const t = useTranslations("properties.other");
  const [query, setQuery] = useState("");
  const [newKey, setNewKey] = useState("");
  const [newValue, setNewValue] = useState("");
  // One instance of each value input, placed in the key cell on narrow screens and its own column otherwise.
  const mobile = useIsMobile();
  const keys = [...new Set([...saved.values.keys(), ...Object.keys(draft.changes)])]
    .filter((key) => !FIELDS.has(key))
    .sort((a, b) => a.localeCompare(b));
  const shown = keys.filter((key) => key.toLowerCase().includes(query.trim().toLowerCase()));
  const candidate = newKey.trim();
  // A typed key added here would leave this table and change a field on another tab unseen.
  const keyError = !candidate ? null : !validKey(candidate) ? t("badKey") : FIELDS.has(candidate) ? t("typedKey") : null;

  const add = () => {
    if (!candidate || keyError) return;
    const key = candidate;
    onSet(key, newValue);
    setNewKey("");
    setNewValue("");
  };
  const enter = (event: KeyboardEvent) => {
    if (event.key === "Enter") {
      event.preventDefault();
      add();
    }
  };

  const newValueInput = (
    <Input value={newValue} onChange={(event) => setNewValue(event.target.value)} onKeyDown={enter} placeholder={t("newValue")} aria-label={t("newValue")} className="h-8 font-mono text-xs md:text-xs" />
  );

  return (
    <section className="rounded-2xl border bg-card p-5 @xl:p-6" aria-labelledby="other-title">
      <header className="mb-4 flex flex-wrap items-end justify-between gap-3">
        <div className="space-y-1">
          <h2 id="other-title" className="text-sm font-semibold">{t("title")}</h2>
          <p className="text-sm text-muted-foreground">{t("text")}</p>
        </div>
        <div className="relative w-full @xl:w-64">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search")} aria-label={t("search")} className="pl-8" />
        </div>
      </header>
      <Table className="table-fixed">
        <TableHeader>
          <TableRow>
            <TableHead className="@3xl:w-[42%]">{t("key")}</TableHead>
            <TableHead className="hidden @3xl:table-cell">{t("value")}</TableHead>
            <TableHead className="w-12 text-right @3xl:w-32"><span className="sr-only">{t("actions")}</span></TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow className="hover:bg-transparent">
            <TableCell className="align-top">
              <Input value={newKey} onChange={(event) => setNewKey(event.target.value)} onKeyDown={enter} placeholder={t("newKey")} aria-label={t("newKey")} aria-invalid={keyError ? true : undefined} aria-describedby={keyError ? "other-key-error" : undefined} className="h-8 font-mono text-xs md:text-xs" />
              {keyError && <p id="other-key-error" className="mt-1 text-xs whitespace-normal text-danger">{keyError}</p>}
              {mobile && <div className="mt-1.5">{newValueInput}</div>}
            </TableCell>
            <TableCell className="hidden align-top @3xl:table-cell">{!mobile && newValueInput}</TableCell>
            <TableCell className="text-right align-top">
              <Button type="button" size="sm" onClick={add} disabled={!candidate || keyError !== null} aria-label={t("add")}>
                <Plus /> <span className="@max-xl:sr-only">{t("add")}</span>
              </Button>
            </TableCell>
          </TableRow>
          {shown.map((key) => {
            const removed = draft.removed.includes(key);
            const locked = managed.has(key);
            const input = (
              <ValueInput name={key} value={valueOf(draft, saved, key) ?? ""} secret={isSecret(key)} disabled={removed || locked} onChange={(value) => onSet(key, value)} />
            );
            return (
              <TableRow key={key} className={cn(removed && "opacity-60")}>
                <TableCell className="font-mono text-xs">
                  <span className={cn("flex min-w-0 items-center gap-1.5", removed && "line-through")}>
                    {isChanged(draft, key) && <span className="size-1.5 shrink-0 rounded-full bg-link"><span className="sr-only">{t("changed")}</span></span>}
                    <span className="truncate" title={key}>{key}</span>
                    {locked && (
                      <>
                        <Lock className="size-3 shrink-0 text-muted-foreground" aria-hidden="true" />
                        <span className="sr-only">{t("managed")}</span>
                      </>
                    )}
                  </span>
                  {mobile && <div className="mt-1.5">{input}</div>}
                </TableCell>
                <TableCell className="hidden @3xl:table-cell">{!mobile && input}</TableCell>
                <TableCell className="text-right">
                  {removed ? (
                    <Button type="button" variant="ghost" size="sm" onClick={() => onRestore(key)}>
                      <RotateCcw /> {t("restore")}
                    </Button>
                  ) : (
                    <Button type="button" variant="ghost" size="icon" className="size-8 text-danger hover:bg-destructive/15" onClick={() => onRemove(key)} disabled={locked} aria-label={t("remove", { key })}>
                      <Trash2 />
                    </Button>
                  )}
                </TableCell>
              </TableRow>
            );
          })}
          {shown.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={3} className="py-8 text-center text-sm whitespace-normal text-muted-foreground">
                {query.trim() ? t("notFound", { query: query.trim() }) : t("empty")}
              </TableCell>
            </TableRow>
          )}
        </TableBody>
      </Table>
    </section>
  );
}
