import { chooseSaveFolders, listSaveFolders } from "@volt/api";
import { ChevronRight, CornerLeftUp, Folder, FolderCheck, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface FolderPickerProps {
  serverId: string;
  /** The folders chosen before. */
  initial: string[];
  onChosen: () => void;
}

const join = (path: string, name: string) => (path ? `${path}/${name}` : name);

/** For a game Demand does not know: browses the server's folders and marks the ones a save is made of. */
export function FolderPicker({ serverId, initial, onChosen }: FolderPickerProps) {
  const t = useTranslations("saves.folders");
  const actionMessage = useActionMessage();
  const [path, setPath] = useState("");
  const [folders, setFolders] = useState<string[]>();
  const [chosen, setChosen] = useState(initial);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    let left = false;
    setFolders(undefined);
    listSaveFolders({ id: serverId, path }).then(
      (answer) => !left && setFolders(answer.folders),
      (failure) => {
        if (left) return;
        setFolders([]);
        setError(actionMessage(failure));
      },
    );
    return () => {
      left = true;
    };
  }, [serverId, path, actionMessage]);

  const toggle = useCallback((folder: string) => {
    setError(undefined);
    // A folder holds what is inside it, so neither its parents nor its children can stand beside it.
    const apart = (other: string) => !other.startsWith(`${folder}/`) && !folder.startsWith(`${other}/`);
    setChosen((all) => (all.includes(folder) ? all.filter((item) => item !== folder) : [...all.filter(apart), folder]));
  }, []);
  const submit = async () => {
    setPending(true);
    setError(undefined);
    try {
      await chooseSaveFolders({ id: serverId, folders: chosen });
      onChosen();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(false);
    }
  };

  return (
    <div className="grid min-h-0 min-w-0 gap-3">
      <div className="flex min-h-64 min-w-0 flex-col overflow-hidden rounded-xl border @4xl:min-h-0">
        <div className="flex min-w-0 items-center gap-2 border-b bg-muted/30 px-3 py-2 text-sm">
          <Button size="sm" variant="ghost" disabled={!path} onClick={() => setPath(path.split("/").slice(0, -1).join("/"))}>
            <CornerLeftUp /> {t("up")}
          </Button>
          <span className="min-w-0 truncate font-mono text-xs text-muted-foreground">{path || t("root")}</span>
        </div>
        <ul className="h-64 divide-y overflow-y-auto">
          {!folders ? (
            <li className="flex items-center gap-2 px-4 py-3 text-sm text-muted-foreground">
              <CubeSpinner />
            </li>
          ) : folders.length === 0 ? (
            <li className="px-4 py-3 text-sm text-muted-foreground">{t("none")}</li>
          ) : (
            folders.map((name) => {
              const full = join(path, name);
              const on = chosen.includes(full);
              const Icon = on ? FolderCheck : Folder;
              return (
                <li key={name} className="flex min-w-0 items-center gap-2 pr-2">
                  <button
                    type="button"
                    onClick={() => setPath(full)}
                    aria-label={t("open", { name })}
                    className="flex min-w-0 flex-1 items-center gap-2.5 px-4 py-2.5 text-left text-sm outline-none hover:bg-accent/40 focus-visible:ring-[3px] focus-visible:ring-ring/50"
                  >
                    <Icon className={on ? "size-4 shrink-0 text-link" : "size-4 shrink-0 text-muted-foreground"} aria-hidden="true" />
                    <span className="truncate">{name}</span>
                    <ChevronRight className="ml-auto size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
                  </button>
                  <Button size="sm" variant={on ? "secondary" : "outline"} aria-pressed={on} aria-label={on ? t("remove", { name }) : t("choose", { name })} onClick={() => toggle(full)}>
                    {on ? t("chosen") : t("add")}
                  </Button>
                </li>
              );
            })
          )}
        </ul>
      </div>
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      <div className="flex min-w-0 flex-wrap items-center gap-2">
        {chosen.map((folder) => (
          <span key={folder} className="flex min-w-0 items-center gap-1 rounded-full border border-primary/40 bg-primary/10 py-0.5 pr-0.5 pl-3 font-mono text-xs">
            <span className="truncate">{folder}</span>
            <button type="button" onClick={() => toggle(folder)} aria-label={t("remove", { name: folder })} className="grid size-6 shrink-0 place-items-center rounded-full outline-none hover:bg-primary/20 focus-visible:ring-[3px] focus-visible:ring-ring/50">
              <X className="size-3.5" aria-hidden="true" />
            </button>
          </span>
        ))}
        <Button className="ml-auto" disabled={chosen.length === 0 || pending} onClick={() => void submit()}>
          {pending && <CubeSpinner />} {t("submit", { count: chosen.length })}
        </Button>
      </div>
    </div>
  );
}
