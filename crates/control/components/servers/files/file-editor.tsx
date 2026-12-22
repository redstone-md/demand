import { saveFile } from "@volt/api";
import { FileText, Save, X } from "lucide-react";
import { useState, type KeyboardEvent } from "react";
import { useTranslations } from "use-intl";
import { useAction } from "volt-rs/actions";

import { useUnsaved } from "@/components/servers/frame/unsaved";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface FileEditorProps {
  serverId: string;
  path: string;
  content: string;
  onClose: () => void;
}

/** A text file opened for editing; Save writes it back to the machine, Ctrl+S too. */
export function FileEditor({ serverId, path, content, onClose }: FileEditorProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("servers.files");
  const [text, setText] = useState(content);
  const [stored, setStored] = useState(content);
  const save = useAction(saveFile, { refresh: true });
  const changed = text !== stored;
  useUnsaved(changed);
  const name = path.split("/").pop() ?? path;

  const write = async () => {
    if (save.pending) return;
    const sent = text;
    try {
      await save.run({ id: serverId, path, content: sent });
      setStored(sent);
    } catch {
      // The error is shown under the editor.
    }
  };

  const keys = (event: KeyboardEvent) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      void write();
    }
  };

  const status = save.pending ? t("saving") : changed ? t("unsaved") : save.data ? t("saved") : "";
  return (
    <section aria-label={t("editor", { name })} className="flex min-h-96 min-w-0 flex-col overflow-hidden rounded-2xl border bg-card tall:min-h-0">
      <header className="flex flex-wrap items-center gap-3 border-b px-4 py-3">
        <FileText className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <h2 className="min-w-0 flex-1 truncate font-mono text-sm font-medium">{path}</h2>
        <span role="status" className="text-xs text-muted-foreground">
          {status}
        </span>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" onClick={write} disabled={save.pending || !changed}>
            <Save /> {t("save")}
          </Button>
          <Button size="sm" variant="outline" onClick={onClose}>
            <X /> {t("close")}
          </Button>
        </div>
      </header>
      <Textarea
        value={text}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={keys}
        aria-label={t("editor", { name })}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        wrap="off"
        className="field-sizing-fixed min-h-0 flex-1 resize-none rounded-none border-0 bg-transparent p-4 font-mono text-xs leading-5 shadow-none focus-visible:ring-0 md:text-xs dark:bg-transparent"
      />
      {save.error !== undefined && (
        <p className="border-t px-4 py-2 text-sm text-danger">{actionMessage(save.error, "content")}</p>
      )}
    </section>
  );
}
