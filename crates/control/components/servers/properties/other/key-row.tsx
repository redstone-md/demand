import { Eye, EyeOff, Lock, RotateCcw, Trash2 } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";

import { ChangedMark } from "../controls/label";
import { fromInput, isChanged, removeKey, restoreKey, setValue, toInput, valueOf } from "../draft";
import { useEditor } from "../editor-context";
import { isSecret } from "../schema";

/** A key without a field of its own: its name and value as the file has them. */
export function KeyRow({ name }: { name: string }) {
  const t = useTranslations("properties");
  const { draft, saved, managed, edit } = useEditor();
  const [revealed, setRevealed] = useState(false);
  const removed = draft.removed.includes(name);
  const locked = managed.has(name);
  const secret = isSecret(name);
  return (
    <li className={cn("grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 py-2 @2xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)_2.25rem]", removed && "opacity-60")}>
      <span className="flex min-w-0 items-center gap-1.5 font-mono text-xs" title={locked ? t("other.managed") : name}>
        <span className={cn("truncate", removed && "line-through")}>{name}</span>
        {locked && <Lock className="size-3 shrink-0 text-muted-foreground" aria-label={t("other.managed")} />}
        <ChangedMark shown={isChanged(draft, name)} />
      </span>
      <span className="col-span-2 flex min-w-0 gap-1.5 @2xl:col-span-1 @2xl:col-start-2 @2xl:row-start-1">
        <Input
          aria-label={t("other.valueOf", { key: name })}
          type={secret && !revealed ? "password" : "text"}
          autoComplete="off"
          spellCheck={false}
          value={toInput(valueOf(draft, saved, name) ?? "")}
          placeholder={t("diff.empty")}
          disabled={removed || locked}
          onChange={(event) => edit(setValue(draft, saved, name, fromInput(event.target.value)))}
          className="h-8 min-w-0 flex-1 font-mono md:text-xs"
        />
        {secret && (
          <Button type="button" variant="ghost" size="icon" className="size-8" onClick={() => setRevealed(!revealed)} aria-label={t(revealed ? "hide" : "reveal")}>
            {revealed ? <EyeOff /> : <Eye />}
          </Button>
        )}
      </span>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        disabled={locked}
        onClick={() => edit(removed ? restoreKey(draft, name) : removeKey(draft, saved, name))}
        aria-label={removed ? t("other.restore") : t("other.remove", { key: name })}
        title={removed ? t("other.restore") : undefined}
        className={cn("col-start-2 row-start-1 size-8 text-muted-foreground @2xl:col-start-3", !removed && "hover:bg-destructive/15 hover:text-danger")}
      >
        {removed ? <RotateCcw /> : <Trash2 />}
      </Button>
    </li>
  );
}
