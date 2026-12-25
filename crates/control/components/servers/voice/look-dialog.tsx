import { setVoiceIcon, setVoicePicture, type VoiceChannel, type VoiceLooks } from "@volt/api";
import { Ban, Check, Upload } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { designUrl, iconUrl, isDesign } from "@/components/servers/voice/looks";
import type { Act } from "@/components/servers/voice/use-voice";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { cn } from "@/lib/utils";

/** The panel's own limit, checked here first so a large picture is not sent for nothing. */
const LIMIT = 4 * 1024 * 1024;

interface LookDialogProps {
  serverId: string;
  channel: VoiceChannel;
  looks: VoiceLooks;
  pending: boolean;
  act: Act;
  onClose: () => void;
}

/** The picture and the icon of a channel; a click applies one at once. */
export function LookDialog({ serverId, channel, looks, pending, act, onClose }: LookDialogProps) {
  const t = useTranslations("voice.look");
  const tVoice = useTranslations("voice");
  const picker = useRef<HTMLInputElement>(null);
  const [error, setError] = useState<string>();
  const divider = channel.divider != null;
  const target = { id: serverId, channel: channel.id };
  const design = looks.designs.find((name) => isDesign(channel.picture, name));
  const own = channel.picture !== "" && !design;
  const apply = async (change: () => Promise<unknown>) => setError(await act(change));
  const upload = (file: File | undefined) => {
    if (picker.current) picker.current.value = "";
    if (!file) return;
    if (file.size > LIMIT) setError(t("tooLarge"));
    else void apply(() => setVoicePicture({ ...target, file }));
  };
  const strip = (key: string, label: string, active: boolean, onPick: () => void, picture: ReactNode) => (
    <Choice key={key} label={label} active={active} disabled={pending} onPick={onPick} className="h-11 w-full justify-start bg-zinc-900 text-white">
      {picture}
      <span className="relative truncate px-3 text-sm font-medium drop-shadow">{label}</span>
    </Choice>
  );
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle className="min-w-0 break-words">{t("title", { name: channel.divider ?? channel.name })}</DialogTitle>
          <DialogDescription>{t("text")}</DialogDescription>
        </DialogHeader>
        <div className="grid min-w-0 gap-5">
          <fieldset className="grid min-w-0 gap-2.5">
            <legend className="mb-2.5 flex items-center gap-2 text-sm font-medium">
              {t("picture")} {pending && <CubeSpinner />}
            </legend>
            <div className="grid gap-2 sm:grid-cols-2">
              {strip("none", t("none"), !channel.picture, () => void apply(() => setVoicePicture({ ...target, reset: true })), null)}
              {strip("own", t("upload"), own, () => picker.current?.click(), own ? <Fill src={channel.picture} /> : <Upload className="absolute right-3 size-4 opacity-70" aria-hidden="true" />)}
              {looks.designs.map((name) =>
                strip(name, t(`designs.${name as "aurora"}`), design === name, () => void apply(() => setVoicePicture({ ...target, preset: name })), <Fill src={designUrl(name, divider)} />),
              )}
            </div>
            <input
              ref={picker}
              type="file"
              accept="image/png,image/jpeg,image/webp"
              className="hidden"
              tabIndex={-1}
              aria-hidden="true"
              onChange={(event) => upload(event.target.files?.[0])}
            />
            <p role={error ? "alert" : undefined} className={cn("text-xs", error ? "text-danger" : "text-muted-foreground")}>
              {error ?? t("uploadHint")}
            </p>
          </fieldset>
          {!divider && (
            <fieldset className="min-w-0">
              <legend className="mb-2.5 text-sm font-medium">{t("icon")}</legend>
              <div className="flex flex-wrap gap-2">
                <Choice label={t("none")} active={!channel.icon} disabled={pending} onPick={() => void apply(() => setVoiceIcon(target))} className="size-11">
                  <Ban className="size-4 text-muted-foreground" aria-hidden="true" />
                </Choice>
                {looks.icons.map((name) => (
                  <Choice key={name} label={t(`icons.${name as "lobby"}`)} active={channel.icon === name} disabled={pending} onPick={() => void apply(() => setVoiceIcon({ ...target, icon: name }))} className="size-11">
                    <img src={iconUrl(name)} alt="" className="size-6 [image-rendering:pixelated]" />
                  </Choice>
                ))}
              </div>
            </fieldset>
          )}
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {tVoice("close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

const Fill = ({ src }: { src: string }) => <img src={src} alt="" loading="lazy" className="absolute inset-0 size-full object-cover" />;

interface ChoiceProps {
  label: string;
  active: boolean;
  disabled: boolean;
  onPick: () => void;
  className?: string;
  children: ReactNode;
}

function Choice({ label, active, disabled, onPick, className, children }: ChoiceProps) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={active}
      disabled={disabled}
      onClick={onPick}
      className={cn(
        "relative flex min-w-0 items-center justify-center overflow-hidden rounded-lg border ring-offset-2 ring-offset-background outline-none hover:ring-2 hover:ring-border focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:opacity-60",
        active && "ring-2 ring-link hover:ring-link",
        className,
      )}
    >
      {children}
      {active && (
        <span className="absolute top-0.5 right-0.5 grid size-4 place-items-center rounded-full bg-primary text-primary-foreground">
          <Check className="size-2.5" aria-hidden="true" />
        </span>
      )}
    </button>
  );
}
