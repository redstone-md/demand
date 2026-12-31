import { installMap, mapDetails, type MapDetails, type MapFile, type MapHit, type SaveJob } from "@volt/api";
import { CheckCircle2, ExternalLink, Info, TriangleAlert, Upload } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { useLocale, useTranslations } from "use-intl";

import { OptionSelect } from "@/components/app/option-select";
import { CubeLoader, CubeSpinner } from "@/components/motion/cube-loader";
import { formatBytes } from "@/components/machines/format";
import { RichText } from "@/components/packs/rich-text";
import { shortDate } from "@/components/servers/plugins/format";
import { MapPicture } from "@/components/servers/saves/maps/map-card";
import { PlayNow, type PlayState } from "@/components/servers/saves/play-now";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

/** CurseForge's "Modded World" category. */
const MODDED = "Modded World";

interface MapDialogProps {
  serverId: string;
  /** The server's Minecraft version; empty while it is unknown. */
  gameVersion: string;
  state: PlayState;
  /** Another change of the saves runs. */
  busy: boolean;
  target: MapHit | null;
  onClose: () => void;
  onStarted: (job: SaveJob) => void;
  onImport: () => void;
}

/** A map with its pictures, its text and its versions, and the button that installs it. */
export function MapDialog({ serverId, gameVersion, state, busy, target, onClose, onStarted, onImport }: MapDialogProps) {
  const t = useTranslations("saves.maps.dialog");
  const catalog = useTranslations("saves.maps");
  const locale = useLocale();
  const actionMessage = useActionMessage();
  const fileId = useId();
  // Kept while the dialog closes, so its content does not vanish first.
  const last = useRef(target);
  if (target) last.current = target;
  const map = last.current;
  const [details, setDetails] = useState<MapDetails>();
  const [chosen, setChosen] = useState<number>();
  const [picture, setPicture] = useState<string>();
  const [play, setPlay] = useState(true);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  const project = target?.project;
  useEffect(() => {
    if (project === undefined) return;
    let left = false;
    setDetails(undefined);
    setPicture(undefined);
    setError(undefined);
    mapDetails({ id: serverId, project }).then(
      (answer) => {
        if (left) return;
        setDetails(answer);
        setChosen(answer.suggested ?? answer.files[0]?.file);
      },
      (failure) => !left && setError(actionMessage(failure)),
    );
    return () => {
      left = true;
    };
  }, [serverId, project, actionMessage]);

  const file = details?.files.find((item) => item.file === chosen);
  const allowed = !state.running || state.power;
  const install = async () => {
    if (!map || !file) return;
    setPending(true);
    setError(undefined);
    try {
      const go = play && allowed && file.fit !== "newer";
      onStarted(await installMap({ id: serverId, project: map.project, file: file.file, play: go, restart: go && state.running }));
      onClose();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(false);
    }
  };
  const bring = () => {
    onClose();
    onImport();
  };

  return (
    <Dialog open={target !== null} onOpenChange={(open) => !open && !pending && onClose()}>
      <DialogContent className="flex max-h-[90dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-3xl">
        <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
          <MapPicture src={picture ?? details?.screenshots[0]?.url ?? map?.picture} className="aspect-[21/9] w-full max-sm:aspect-video" />
          <div className="grid min-w-0 gap-5 p-5 sm:p-6">
            {details && details.screenshots.length > 1 && (
              <div role="group" aria-label={t("pictures")} className="-mx-1 flex gap-2 overflow-x-auto px-1 pb-1">
                {details.screenshots.map((shot, index) => (
                  <button
                    key={shot.url}
                    type="button"
                    aria-label={shot.title || `${t("pictures")} ${index + 1}`}
                    aria-pressed={(picture ?? details.screenshots[0].url) === shot.url}
                    onClick={() => setPicture(shot.url)}
                    className="shrink-0 rounded-lg border-2 border-transparent outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-pressed:border-primary"
                  >
                    <MapPicture src={shot.thumbnail} className="h-14 w-24 rounded-md" />
                  </button>
                ))}
              </div>
            )}
            <DialogHeader className="text-left">
              <DialogTitle className="text-xl text-balance">{map?.name}</DialogTitle>
              <DialogDescription>{map?.summary}</DialogDescription>
              <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
                {map?.author && <span>{catalog("by", { author: map.author })}</span>}
                {map?.page && (
                  <a href={map.page} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-link underline-offset-4 hover:underline">
                    {t("page")} <ExternalLink className="size-3.5" aria-hidden="true" />
                  </a>
                )}
              </p>
            </DialogHeader>
            {!details ? (
              !error && (
                <div className="grid place-items-center py-8">
                  <CubeLoader label={t("loading")} />
                </div>
              )
            ) : (
              <>
                {details.files.length === 0 ? (
                  <p className="text-sm text-muted-foreground">{t("noFiles")}</p>
                ) : (
                  <div className="grid gap-2">
                    <Label htmlFor={fileId}>{t("file")}</Label>
                    <OptionSelect
                      id={fileId}
                      value={String(chosen)}
                      onValueChange={(next) => setChosen(Number(next))}
                      options={details.files.map((item) => ({
                        value: String(item.file),
                        label: [item.name, versionsOf(item), formatBytes(item.size), shortDate(item.date, locale)].filter(Boolean).join(" · "),
                      }))}
                    />
                    {file && <Fit file={file} server={gameVersion} />}
                    {details.map.categories.includes(MODDED) && <Note tone="warn">{t("mods")}</Note>}
                  </div>
                )}
                <section className="grid min-w-0 gap-2">
                  <h3 className="text-sm font-medium">{t("about")}</h3>
                  {details.description ? (
                    <RichText html={details.description} />
                  ) : (
                    <p className="text-sm text-muted-foreground">{t("noText")}</p>
                  )}
                </section>
              </>
            )}
          </div>
        </div>
        {(details || error) && (
          <div className="grid shrink-0 gap-3 border-t bg-background p-4 sm:px-6">
            {error && (
              <p role="alert" className="text-sm text-danger">
                {error}
              </p>
            )}
            {details && file && !file.installable ? (
              <>
                <p className="text-sm text-muted-foreground">{t("forbidden")}</p>
                <DialogFooter>
                  <Button variant="outline" onClick={bring}>
                    <Upload /> {t("import")}
                  </Button>
                  {map?.page && (
                    <Button asChild>
                      <a href={`${map.page}/files/${file.file}`} target="_blank" rel="noreferrer">
                        <ExternalLink /> {t("download")}
                      </a>
                    </Button>
                  )}
                </DialogFooter>
              </>
            ) : (
              details &&
              file && (
                <div className="grid items-center gap-3 sm:grid-cols-[minmax(0,1fr)_auto]">
                  <PlayNow label={t("play")} state={state} checked={play && file.fit !== "newer"} onChange={setPlay} />
                  <Button size="lg" disabled={pending || busy} onClick={() => void install()}>
                    {pending && <CubeSpinner />} {t("install")}
                  </Button>
                </div>
              )
            )}
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}

const versionsOf = (file: MapFile) => {
  const [first, ...rest] = file.gameVersions;
  return first ? `${first}${rest.length > 0 ? ` +${rest.length}` : ""}` : "";
};

/** Whether the chosen file suits the server. */
function Fit({ file, server }: { file: MapFile; server: string }) {
  const t = useTranslations("saves.maps.dialog");
  if (file.fit === "unknown") return <Note tone="plain">{server ? t("unnamed") : t("unknown")}</Note>;
  return <Note tone={file.fit === "exact" ? "good" : file.fit === "newer" ? "warn" : "plain"}>{t(file.fit, { version: server })}</Note>;
}

function Note({ tone, children }: { tone: "good" | "warn" | "plain"; children: string }) {
  const Icon = { good: CheckCircle2, warn: TriangleAlert, plain: Info }[tone];
  return (
    <p className={cn("flex items-start gap-2 text-sm", { good: "text-link", warn: "text-chart-4", plain: "text-muted-foreground" }[tone])}>
      <Icon className="mt-0.5 size-4 shrink-0" aria-hidden="true" /> {children}
    </p>
  );
}
