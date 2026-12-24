import { createPackServer, planPack, readPack, type NewPackServerPage, type PackDetails, type PackPreview, type PackVersion } from "@volt/api";
import { Replace } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";

import { CloudQuote } from "@/components/clouds/cloud-quote";
import { HiddenInputs } from "@/components/forms/hidden-inputs";
import { Stepper } from "@/components/forms/stepper";
import { useActionForm } from "@/components/forms/use-action-form";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { PackPlan } from "@/components/packs/pack-plan";
import { SourceIcon } from "@/components/packs/source";
import { usePackMarks } from "@/components/packs/use-pack-marks";
import { usePackVersions } from "@/components/packs/use-pack-versions";
import { VersionPicker } from "@/components/packs/version-picker";
import { formatMemory } from "@/components/servers/memory";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Skeleton } from "@/components/ui/skeleton";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const FIELDS = ["name", "memory", "machine", "eula"];
const MAX_NAME = 48;

/** The form of a server made from a pack, with what the pack brings beside it. */
export function NewPackServer({ page }: { page: NewPackServerPage }) {
  const { source, project } = page;
  const t = useTranslations("packs");
  const servers = useTranslations("servers");
  const steps = useTranslations("common.steps");
  const marks = usePackMarks(page.game.id);
  const list = usePackVersions(source, project);
  const [picked, setPicked] = useState<PackVersion>();
  const versionId = picked?.id ?? page.version ?? list.versions?.[0]?.id;
  const version = picked ?? list.versions?.find((item) => item.id === versionId);
  const details = useLoaded<PackDetails>(`${source}:${project}`, () => readPack({ source, project }));
  const plan = useLoaded<PackPreview>(versionId, () => planPack({ source, project, version: versionId as string }));
  const { pending, formAction, field, status } = useActionForm(createPackServer, FIELDS);
  const title = details.value?.card.title;
  const suggested = plan.value ? Math.min(page.memory.max, Math.max(page.memory.min, plan.value.memoryMb)) : page.memory.default;
  const mods = plan.value?.mods;
  const hint = plan.value && (mods == null ? t("new.memoryGuess", { memory: formatMemory(suggested) }) : t("new.memoryHint", { memory: formatMemory(suggested), mods }));
  const machines = [
    { value: "auto", label: servers("form.auto"), hint: servers("form.autoHint") },
    ...page.machines.map((machine) => ({ value: machine.id, label: machine.online ? machine.name : servers("form.offline", { name: machine.name }) })),
  ];
  const ready = plan.value && plan.value.blocked.length === 0;
  return (
    <form action={formAction} className="grid min-h-0 flex-1 gap-4 @5xl:grid-cols-[minmax(0,1fr)_22rem]">
      <HiddenInputs values={{ source, project, version: versionId, owner: page.owner, market: "ondemand", wakeOnJoin: "on" }} />
      <section data-reveal className="@container flex min-h-0 min-w-0 flex-col rounded-2xl border bg-card">
        <div className="border-b px-5 py-4 @4xl:px-8">
          <Stepper label={steps("label")} steps={marks} current={2} />
        </div>
        <div className="min-h-0 flex-1 tall:overflow-y-auto">
          <div className="mx-auto grid w-full max-w-3xl content-center gap-6 px-5 py-6 tall:min-h-full @4xl:px-8">
            <header>
              <h1 className="text-xl font-semibold tracking-tight">{t("new.title")}</h1>
              <p className="text-sm text-muted-foreground">{t("new.lead")}</p>
            </header>
            <div className="grid items-start gap-5 @2xl:grid-cols-2">
              <div className="min-w-0">
                {title || details.error ? field({ name: "name", label: servers("form.name"), defaultValue: (title ?? "").slice(0, MAX_NAME) }) : <Skeleton className="h-15" />}
              </div>
              <div className="grid min-w-0 gap-2">
                <Label asChild>
                  <span>{t("new.version")}</span>
                </Label>
                {source === "file" ? (
                  <p className="flex h-9 min-w-0 items-center gap-2 text-sm">
                    <SourceIcon source="file" className="text-muted-foreground" />
                    <span className="truncate">{version ? version.name || t("upload.unnamed") : list.error ? "—" : t("loading")}</span>
                  </p>
                ) : (
                  <VersionButton list={list} source={source} project={project} version={version} onPick={setPicked} />
                )}
              </div>
            </div>
            <div key={`memory:${plan.value?.version ?? ""}`}>
              {field({
                name: "memory",
                label: servers("form.memory"),
                type: "memory",
                min: page.memory.min,
                max: page.memory.max,
                hint,
                defaultValue: String(suggested),
              })}
            </div>
            {field({ name: "machine", label: servers("form.machine"), required: false, type: machines.length <= 4 ? "cards" : undefined, options: machines, defaultValue: "auto" })}
            {page.cloud && <CloudQuote plan={page.cloud} memory={String(suggested)} machine="auto" market="ondemand" />}
          </div>
        </div>
        <div className="flex flex-wrap items-center justify-end gap-3 border-t px-5 py-3.5 @4xl:px-8">
          <div className="mr-auto min-w-0 basis-72 @max-4xl:grow">
            {field({
              name: "eula",
              label: servers("form.eula"),
              type: "checkbox",
              required: false,
              link: { href: "https://aka.ms/MinecraftEULA", label: servers("form.eulaLink") },
            })}
          </div>
          {status}
          <Button type="submit" size="lg" disabled={pending || !ready}>
            {pending && <CubeSpinner />} {t("new.create")}
          </Button>
        </div>
      </section>
      <PackPlan card={details.value?.card} version={version?.name} plan={plan.value} error={plan.error ?? list.error} />
    </form>
  );
}

/** The answer for `key`; the one before is dropped as soon as the key changes. Nothing is asked without a key. */
function useLoaded<T>(key: string | undefined, load: () => Promise<T>) {
  const actionMessage = useActionMessage();
  const [state, setState] = useState<{ key?: string; value?: T; error?: string }>({});
  useEffect(() => {
    if (!key) return;
    let live = true;
    load()
      .then((value) => live && setState({ key, value }))
      .catch((failure) => live && setState({ key, error: actionMessage(failure) }));
    return () => {
      live = false;
    };
  }, [key]);
  return state.key === key ? state : {};
}

interface VersionButtonProps {
  list: ReturnType<typeof usePackVersions>;
  source: NewPackServerPage["source"];
  project: string;
  version?: PackVersion;
  onPick: (version: PackVersion) => void;
}

function VersionButton({ list, source, project, version, onPick }: VersionButtonProps) {
  const t = useTranslations("packs");
  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button type="button" variant="outline" className="w-full min-w-0 justify-between">
          <span className="truncate font-normal">{version?.name ?? (list.versions ? t("installed.change") : t("loading"))}</span>
          <Replace className="text-muted-foreground" />
        </Button>
      </DialogTrigger>
      <DialogContent className="flex max-h-[85dvh] flex-col sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("new.version")}</DialogTitle>
          <DialogDescription>{version?.name}</DialogDescription>
        </DialogHeader>
        <div className="-mx-6 min-h-0 flex-1 overflow-y-auto px-6">
          <VersionPicker source={source} project={project} list={list} selected={version?.id} onSelect={onPick} />
        </div>
      </DialogContent>
    </Dialog>
  );
}
