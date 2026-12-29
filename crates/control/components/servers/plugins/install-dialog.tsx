import { pluginDependencies, pluginVersions, type DependencyItem, type DependencyView, type PlatformView, type ProjectVersions } from "@volt/api";
import { CheckCircle2, ExternalLink, TriangleAlert } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { newestGameVersion } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { VersionList } from "@/components/servers/plugins/version-list";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** What the dialog opens on: a catalog hit, or an installed project to update. */
export interface InstallTarget {
  project: string;
  title: string;
  /** Preselected, such as the newest version for an update. */
  preferred?: string;
  update?: boolean;
}

export interface InstallChoice {
  project: string;
  version: string;
  dependencies: boolean;
}

interface InstallDialogProps {
  serverId: string;
  platform: PlatformView;
  target: InstallTarget | null;
  onClose: () => void;
  onSubmit: (choice: InstallChoice) => void;
}

/** Picks a version of a project, shows its compatibility, dependencies and changelog, and installs it. */
export function InstallDialog({ serverId, platform, target, onClose, onSubmit }: InstallDialogProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("plugins.dialog");
  const dependenciesId = useId();
  const [data, setData] = useState<ProjectVersions>();
  const [error, setError] = useState<string>();
  const [selected, setSelected] = useState<string>();
  const [expanded, setExpanded] = useState(false);
  const [dependencies, setDependencies] = useState<DependencyView>();
  const [withDependencies, setWithDependencies] = useState(true);

  useEffect(() => {
    setData(undefined);
    setError(undefined);
    setExpanded(false);
    setWithDependencies(true);
    if (!target) return;
    let live = true;
    pluginVersions({ id: serverId, project: target.project, preferred: target.preferred })
      .then((result) => {
        if (!live) return;
        setData(result);
        setSelected(result.selected ?? undefined);
      })
      .catch((failure) => live && setError(actionMessage(failure)));
    return () => {
      live = false;
    };
  }, [serverId, target]);

  useEffect(() => {
    setDependencies(undefined);
    if (!selected) return;
    let live = true;
    pluginDependencies({ id: serverId, version: selected })
      .then((result) => live && setDependencies(result))
      .catch(() => live && setDependencies({ items: [], manual: [], conflicts: [], worksWith: [] }));
    return () => {
      live = false;
    };
  }, [serverId, selected]);

  const version = data?.versions.find((entry) => entry.summary.id === selected);
  const title = data?.project.title ?? target?.title ?? "";
  const missing = dependencies?.items.filter((item) => !item.installed).length ?? 0;
  const submit = () => {
    if (!data || !selected) return;
    onSubmit({ project: data.project.id, version: selected, dependencies: withDependencies });
    onClose();
  };

  return (
    <Dialog open={target !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[90vh] flex-col gap-4 sm:max-w-2xl">
        <DialogHeader className="flex-row items-center gap-3 text-left">
          <ProjectIcon title={title} iconUrl={data?.project.iconUrl} color={data?.project.color} />
          <div className="min-w-0">
            <DialogTitle className="truncate">{target?.update ? t("updateTitle", { name: title }) : t("title", { name: title })}</DialogTitle>
            <DialogDescription className="line-clamp-2">{data?.project.description}</DialogDescription>
          </div>
        </DialogHeader>
        <div className="-mx-6 flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-6">
          {error ? (
            <p className="text-sm text-danger">{error}</p>
          ) : !data ? (
            <p className="flex items-center gap-2 text-sm text-muted-foreground">
              <CubeSpinner /> {t("loading")}
            </p>
          ) : data.versions.length === 0 ? (
            <p className="text-sm text-muted-foreground">{t("noVersions", { software: platform.software })}</p>
          ) : (
            <>
              <section className="flex flex-col gap-2">
                <h3 className="text-sm font-medium">{t("versions")}</h3>
                <VersionList versions={data.versions} selected={selected} expanded={expanded} onSelect={setSelected} onExpand={() => setExpanded(true)} />
              </section>
              {version && (
                <p className={`flex items-start gap-2 text-sm ${version.compatible ? "text-link" : "text-chart-4"}`}>
                  {version.compatible ? <CheckCircle2 className="mt-0.5 size-4 shrink-0" /> : <TriangleAlert className="mt-0.5 size-4 shrink-0" />}
                  {platform.live
                    ? t("live", { software: platform.software })
                    : !platform.gameVersion
                    ? t("loaderOnly", { software: platform.software })
                    : version.compatible
                      ? t("compatible", { software: platform.software, version: platform.gameVersion })
                      : t("incompatible", {
                          version: newestGameVersion(version.summary.gameVersions) ?? "?",
                          server: platform.gameVersion,
                        })}
                </p>
              )}
              <section className="flex flex-col gap-2">
                <h3 className="text-sm font-medium">{t("dependencies")}</h3>
                {!dependencies ? (
                  <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground"><CubeSpinner /> {t("loading")}</p>
                ) : dependencies.items.length === 0 && dependencies.manual.length === 0 ? (
                  <p className="text-sm text-muted-foreground">{t("noDependencies")}</p>
                ) : (
                  <>
                    {missing > 0 && (
                      <Label htmlFor={dependenciesId} className="flex items-center gap-2 text-sm font-normal">
                        <Switch id={dependenciesId} checked={withDependencies} onCheckedChange={setWithDependencies} />
                        {t("withDependencies", { count: missing })}
                      </Label>
                    )}
                    <Projects items={dependencies.items} />
                  </>
                )}
                {dependencies && dependencies.manual.length > 0 && (
                  <p className="text-sm text-chart-4">{t("manual", { files: dependencies.manual.join(", ") })}</p>
                )}
                {dependencies && dependencies.conflicts.length > 0 && (
                  <p className="text-sm text-chart-4">{t("conflicts", { names: dependencies.conflicts.join(", ") })}</p>
                )}
              </section>
              {dependencies && dependencies.worksWith.length > 0 && (
                <section className="flex flex-col gap-2">
                  <h3 className="text-sm font-medium">{t("worksWith")}</h3>
                  <Projects items={dependencies.worksWith} />
                </section>
              )}
              {/* uMod keeps no changelogs. */}
              {!platform.live && (
                <section className="flex flex-col gap-2">
                  <h3 className="text-sm font-medium">{t("changelog")}</h3>
                  <pre className="max-h-48 overflow-auto rounded-lg border bg-muted/30 p-3 font-sans text-xs whitespace-pre-wrap text-muted-foreground">
                    {version?.changelog.trim() || t("noChangelog")}
                  </pre>
                </section>
              )}
            </>
          )}
        </div>
        <DialogFooter className="flex-col-reverse gap-2 sm:flex-row sm:items-center sm:justify-between">
          {data ? (
            <a
              href={`${platform.projectUrl}${data.project.slug}`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 text-sm text-link hover:underline"
            >
              {t("view", { catalog: platform.catalog })} <ExternalLink className="size-3.5" aria-hidden="true" />
            </a>
          ) : (
            <span />
          )}
          <span className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button disabled={!selected} onClick={submit}>
              {target?.update ? t("update") : t("install")}
            </Button>
          </span>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Projects({ items }: { items: DependencyItem[] }) {
  const t = useTranslations("plugins.dialog");
  return (
    <ul className="flex flex-col gap-2">
      {items.map(({ project, installed }) => (
        <li key={project.id} className="flex items-center gap-3 text-sm">
          <ProjectIcon title={project.title} iconUrl={project.iconUrl} color={project.color} className="size-7" />
          <span className="min-w-0 flex-1 truncate">{project.title}</span>
          {installed && <span className="text-xs text-muted-foreground">{t("alreadyInstalled")}</span>}
        </li>
      ))}
    </ul>
  );
}
