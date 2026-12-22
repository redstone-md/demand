import { WandSparkles } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";

import { ChangeList } from "../changes/change-list";
import { Tile } from "../controls/tile";
import { useEditor } from "../editor-context";
import { messageId } from "../schema";
import { plan, STYLES, type ServerStyle } from "./styles";

/** Ready styles of a server. Choosing one shows what it would change; it fills the draft and saves nothing. */
export function Presets() {
  const t = useTranslations("properties");
  const { draft, saved, managed, edit } = useEditor();
  const [open, setOpen] = useState(false);
  // Stays while the dialog closes, so its text does not vanish first.
  const [style, setStyle] = useState<ServerStyle>(STYLES[0]);
  const { lines, skipped, next } = plan(style, draft, saved, managed);
  return (
    <Tile title={t("presets.title")} text={t("presets.text")}>
      <div className="grid flex-1 auto-rows-fr gap-2 @sm:grid-cols-2">
        {STYLES.map((one) => {
          const Icon = one.icon;
          return (
            <button
              key={one.id}
              type="button"
              onClick={() => {
                setStyle(one);
                setOpen(true);
              }}
              className="group flex min-w-0 items-start gap-3 rounded-xl border bg-background/40 p-3 text-left transition-[background-color,border-color,scale] outline-none hover:border-link/50 hover:bg-primary/10 focus-visible:ring-[3px] focus-visible:ring-ring/50 active:scale-[0.98] motion-reduce:transition-none"
            >
              <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground transition-colors group-hover:bg-primary/25 group-hover:text-link">
                <Icon className="size-4" aria-hidden="true" />
              </span>
              <span className="min-w-0 space-y-0.5">
                <span className="block text-sm font-medium">{t(`presets.${one.id}.name`)}</span>
                <span className="block text-xs leading-snug text-muted-foreground">{t(`presets.${one.id}.text`)}</span>
              </span>
            </button>
          );
        })}
      </div>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-lg">
          <DialogHeader>
            <DialogTitle>{t(`presets.${style.id}.name`)}</DialogTitle>
            <DialogDescription>{t(`presets.${style.id}.text`)}</DialogDescription>
          </DialogHeader>
          {lines.length > 0 ? <ChangeList lines={lines} /> : <p className="text-sm text-muted-foreground">{t("presets.nothing")}</p>}
          {skipped.length > 0 && (
            <p className="text-xs text-muted-foreground">{t("presets.skipped", { names: skipped.map((key) => t(`fields.${messageId(key)}.label`)).join(", ") })}</p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setOpen(false)}>
              {t("icon.cancel")}
            </Button>
            <Button
              type="button"
              disabled={lines.length === 0}
              onClick={() => {
                edit(next);
                setOpen(false);
              }}
            >
              <WandSparkles /> {t("presets.apply")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </Tile>
  );
}
