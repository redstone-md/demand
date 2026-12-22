import { createSave, type SaveRules } from "@volt/api";
import { useEffect, useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { PlayNow, type PlayState } from "@/components/servers/saves/play-now";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface CreateDialogProps {
  serverId: string;
  rules: SaveRules;
  state: PlayState;
  open: boolean;
  onClose: () => void;
  onCreated: (save: string, name: string, play: boolean) => void;
}

/** A new, empty save: its name, its seed and the settings that belong to it. */
export function CreateDialog({ serverId, rules, state, open, onClose, onCreated }: CreateDialogProps) {
  const t = useTranslations("saves.create");
  const actions = useTranslations("saves.actions");
  const actionMessage = useActionMessage();
  const id = useId();
  const [name, setName] = useState("");
  const [seed, setSeed] = useState("");
  const [variables, setVariables] = useState<Record<string, string>>({});
  const [play, setPlay] = useState(true);
  const [pending, setPending] = useState(false);
  const [failure, setFailure] = useState<unknown>();

  useEffect(() => {
    if (!open) return;
    setName("");
    setSeed("");
    setFailure(undefined);
    setVariables(Object.fromEntries(rules.variables.map((item) => [item.env, item.value])));
    // The list may be read again while the dialog is open; what was typed stays.
  }, [open]);

  const fields = (failure as { fieldErrors?: Record<string, string[]> } | undefined)?.fieldErrors ?? {};
  const errorOf = (field: string) => (fields[field] ? actionMessage(failure, field) : undefined);
  const other = failure && !Object.keys(fields).some((field) => field === "name" || field === "seed" || field.startsWith("var."));
  const allowed = !state.running || state.power;
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setFailure(undefined);
    try {
      const { save } = await createSave({ id: serverId, name: name.trim(), seed: seed.trim(), variables });
      onCreated(save, name.trim(), play && allowed);
      onClose();
    } catch (error) {
      setFailure(error);
    } finally {
      setPending(false);
    }
  };

  const field = (key: string, label: string, value: string, change: (value: string) => void, hint?: string, placeholder?: string) => {
    const error = errorOf(key);
    return (
      <div className="grid gap-2">
        <Label htmlFor={`${id}-${key}`}>{label}</Label>
        <Input
          id={`${id}-${key}`}
          value={value}
          onChange={(event) => change(event.target.value)}
          placeholder={placeholder}
          autoComplete="off"
          aria-invalid={error ? true : undefined}
          aria-describedby={error || hint ? `${id}-${key}-hint` : undefined}
          autoFocus={key === "name"}
        />
        {(error || hint) && (
          <p id={`${id}-${key}-hint`} className={error ? "text-sm text-danger" : "text-xs text-muted-foreground"}>
            {error ?? hint}
          </p>
        )}
      </div>
    );
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && !pending && onClose()}>
      <DialogContent>
        <form onSubmit={submit} className="grid gap-4">
          <DialogHeader>
            <DialogTitle>{t("title")}</DialogTitle>
            <DialogDescription>{t("text")}</DialogDescription>
          </DialogHeader>
          {field("name", t("name"), name, setName, undefined, t("placeholder"))}
          {rules.seed && field("seed", t("seed"), seed, setSeed, t("seedHint"))}
          {rules.variables.map((item) => (
            <div key={item.env}>
              {field(`var.${item.env}`, item.name, variables[item.env] ?? "", (value) => setVariables((all) => ({ ...all, [item.env]: value })))}
            </div>
          ))}
          <PlayNow label={t("then")} state={state} checked={play} onChange={setPlay} />
          {other ? (
            <p role="alert" className="text-sm text-danger">
              {actionMessage(failure)}
            </p>
          ) : null}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={pending} onClick={onClose}>
              {actions("cancel")}
            </Button>
            <Button type="submit" disabled={pending || !name.trim()}>
              {pending && <CubeSpinner />} {t("submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
