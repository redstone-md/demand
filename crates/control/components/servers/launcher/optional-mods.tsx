import { launcherMods, setLauncherMods, type LauncherModView, type LauncherView } from "@volt/api";
import { ListChecks, Search } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { useNotify } from "@/components/servers/plugins/toasts";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { Switch } from "@/components/ui/switch";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

interface OptionalModsProps {
  serverId: string;
  /** Mods that are optional now. */
  count: number;
  onView: (view: LauncherView) => void;
}

/** Which mods players switch on themselves, and the way to change it. */
export function OptionalMods({ serverId, count, onView }: OptionalModsProps) {
  const t = useTranslations("launcher.mods");
  const [open, setOpen] = useState(false);
  const [pending, setPending] = useState(false);
  return (
    <div className="flex items-center justify-between gap-4">
      <div className="grid min-w-0 gap-0.5">
        <p className="text-sm leading-none font-medium">{t("title")}</p>
        <p className="text-xs text-muted-foreground">{count > 0 ? t("some", { count }) : t("none")}</p>
      </div>
      <Dialog open={open} onOpenChange={(next) => pending || setOpen(next)}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline">
            <ListChecks /> {t("open")}
          </Button>
        </DialogTrigger>
        <DialogContent className="sm:max-w-2xl">
          <Choice serverId={serverId} onView={onView} pending={pending} onPending={setPending} onClose={() => setOpen(false)} />
        </DialogContent>
      </Dialog>
    </div>
  );
}

interface ChoiceProps extends Omit<OptionalModsProps, "count"> {
  pending: boolean;
  onPending: (pending: boolean) => void;
  onClose: () => void;
}

function Choice({ serverId, onView, pending, onPending, onClose }: ChoiceProps) {
  const t = useTranslations("launcher.mods");
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [mods, setMods] = useState<LauncherModView[]>();
  const [error, setError] = useState<string>();
  const [changed, setChanged] = useState<Record<string, boolean>>({});
  const [query, setQuery] = useState("");
  const [onlyOptional, setOnlyOptional] = useState(false);

  const load = useCallback(async () => {
    setError(undefined);
    try {
      setMods((await launcherMods({ id: serverId })).mods);
    } catch (failure) {
      setError(actionMessage(failure) ?? t("failed"));
    }
    // The messages are the same for the life of the dialog.
  }, [serverId]);
  useEffect(() => void load(), [load]);

  const choices = (mods ?? []).filter((mod) => mod.key in changed && changed[mod.key] !== mod.optional).map(({ key }) => ({ key, optional: changed[key] }));
  const save = async () => {
    onPending(true);
    setError(undefined);
    try {
      onView(await setLauncherMods({ id: serverId, mods: choices }));
      notify({ title: t("saved") });
      onClose();
    } catch (failure) {
      setError(actionMessage(failure) ?? t("failed"));
    } finally {
      onPending(false);
    }
  };
  const wanted = query.trim().toLowerCase();
  const isOptional = (mod: LauncherModView) => changed[mod.key] ?? mod.optional;
  // By what was saved, so a row does not vanish under the pointer when it is switched.
  const shown = mods?.filter((mod) => (!onlyOptional || mod.optional || mod.key in changed) && `${mod.name} ${mod.description}`.toLowerCase().includes(wanted));
  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("title")}</DialogTitle>
        <DialogDescription>{t("text")}</DialogDescription>
      </DialogHeader>
      <div className="flex min-w-0 flex-wrap items-center gap-2">
        <div className="relative min-w-48 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search")} aria-label={t("search")} className="h-10 pl-9" />
        </div>
        <div role="group" aria-label={t("show")} className="flex rounded-lg bg-muted p-1">
          {([false, true] as const).map((only) => (
            <button
              key={String(only)}
              type="button"
              aria-pressed={onlyOptional === only}
              onClick={() => setOnlyOptional(only)}
              className={cn(
                "h-8 rounded-md px-3 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
                onlyOptional === only ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {t(only ? "optional" : "all")}
            </button>
          ))}
        </div>
      </div>
      <div className="h-[min(26rem,50dvh)] min-w-0 overflow-y-auto overscroll-contain rounded-xl border bg-background/40" data-vaul-no-drag>
        {shown ? (
          shown.length > 0 ? (
            <ul className="divide-y">
              {shown.map((mod) => (
                <ModRow key={mod.key} mod={mod} optional={isOptional(mod)} disabled={pending} onChange={(on) => setChanged((before) => ({ ...before, [mod.key]: on }))} />
              ))}
            </ul>
          ) : (
            <p className="grid h-full place-items-center px-6 text-center text-sm text-muted-foreground">{t(mods?.length ? "nothing" : "empty")}</p>
          )
        ) : error ? (
          <div className="grid h-full place-content-center justify-items-center gap-3 px-6">
            <Button size="sm" variant="outline" onClick={() => void load()}>
              {t("retry")}
            </Button>
          </div>
        ) : (
          <div aria-busy="true" className="grid gap-3 p-3">
            <span role="status" className="sr-only">
              {t("loading")}
            </span>
            {[0, 1, 2, 3, 4].map((row) => (
              <Skeleton key={row} className="h-12 rounded-lg" />
            ))}
          </div>
        )}
      </div>
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" disabled={pending} onClick={onClose}>
          {t("cancel")}
        </Button>
        <Button disabled={pending || choices.length === 0} onClick={() => void save()}>
          {t("save")}
        </Button>
      </DialogFooter>
    </>
  );
}

interface ModRowProps {
  mod: LauncherModView;
  optional: boolean;
  disabled: boolean;
  onChange: (optional: boolean) => void;
}

function ModRow({ mod, optional, disabled, onChange }: ModRowProps) {
  const t = useTranslations("launcher.mods");
  const about = mod.known ? mod.description : t("unknown");
  return (
    <li className="flex items-center gap-3 px-3.5 py-2.5">
      <ProjectIcon title={mod.name} iconUrl={mod.iconUrl} className="size-9" />
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium" title={mod.name}>
          {mod.name}
        </p>
        {about && (
          <p className="truncate text-xs text-muted-foreground" title={about}>
            {about}
          </p>
        )}
      </div>
      {mod.needed ? (
        <span className="shrink-0 text-xs text-muted-foreground">{t("needed")}</span>
      ) : (
        <Switch checked={optional} disabled={disabled} onCheckedChange={onChange} aria-label={t("toggle", { name: mod.name })} />
      )}
    </li>
  );
}
