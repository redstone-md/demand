import { packVersions, updateServerPack, type PackVersion, type ServerPackView } from "@volt/api";
import { TriangleAlert } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { PackUpload } from "@/components/packs/pack-upload";
import { usePackVersions } from "@/components/packs/use-pack-versions";
import { VersionPicker } from "@/components/packs/version-picker";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface UpdatePackDialogProps {
  serverId: string;
  pack: ServerPackView;
  /** The version to start on, or `choose` to start on none; `null` keeps the dialog shut. */
  target: PackVersion | "choose" | null;
  canSnapshot: boolean;
  onClose: () => void;
}

/** Another version of a server's pack: what changed, what it does to the world, and a snapshot before it. */
export function UpdatePackDialog(props: UpdatePackDialogProps) {
  return (
    <Dialog open={props.target !== null} onOpenChange={(open) => !open && props.onClose()}>
      <DialogContent className="flex max-h-[88dvh] flex-col sm:max-w-2xl">{props.target && <Update {...props} target={props.target} />}</DialogContent>
    </Dialog>
  );
}

function Update({ serverId, pack, target, canSnapshot, onClose }: UpdatePackDialogProps & { target: PackVersion | "choose" }) {
  const t = useTranslations("packs");
  const common = useTranslations("common");
  const router = useRouter();
  const text = useServerText();
  const actionMessage = useActionMessage();
  const snapshotId = useId();
  const uploaded = pack.source === "file";
  const list = usePackVersions(uploaded ? undefined : pack.source, pack.project);
  const [version, setVersion] = useState(target === "choose" ? undefined : target);
  const [snapshot, setSnapshot] = useState(canSnapshot);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string>();
  const [notice, setNotice] = useState<string>();
  useEffect(() => setError(undefined), [version]);

  const same = version?.id === pack.version;
  const place = (id?: string) => list.versions?.findIndex((item) => item.id === id) ?? -1;
  const older = version && !same && place(pack.version) >= 0 && place(version.id) > place(pack.version);
  const otherGame = version && !version.gameVersions.includes(pack.gameVersion) ? version.gameVersions[0] : undefined;
  const apply = async () => {
    if (!version) return;
    setSaving(true);
    setError(undefined);
    try {
      const saved = await updateServerPack({ id: serverId, version: version.id, snapshot: snapshot ? "on" : null });
      setNotice(text(saved.message));
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setSaving(false);
    }
  };
  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("installed.dialogTitle", { name: pack.title })}</DialogTitle>
        <DialogDescription>{t(uploaded ? "upload.update" : "installed.dialogText")}</DialogDescription>
      </DialogHeader>
      {notice ? (
        <p role="status" className="py-4 text-sm">
          {notice}
        </p>
      ) : (
        <div className="-mx-6 min-h-0 flex-1 overflow-y-auto px-6">
          {uploaded ? (
            <PackUpload onDone={async (id) => setVersion((await packVersions({ source: "file", project: id })).versions[0])} />
          ) : (
            <VersionPicker
              source={pack.source}
              project={pack.project}
              list={list}
              selected={version?.id}
              onSelect={setVersion}
              mark={(item) => item.id === pack.version && <Badge>{t("installed.current")}</Badge>}
            />
          )}
          {uploaded && same && (
            <p role="status" className="mt-3 text-sm text-muted-foreground">
              {t("upload.same")}
            </p>
          )}
        </div>
      )}
      {!notice && version && !same && (
        <div className="grid gap-3 border-t pt-4 text-sm">
          {(older || otherGame) && (
            <p className="flex items-start gap-2 text-chart-4">
              <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {older ? t("installed.older") : t("installed.otherGame", { version: otherGame ?? "" })}
            </p>
          )}
          {canSnapshot ? (
            <div className="flex items-center gap-3">
              <Switch id={snapshotId} checked={snapshot} onCheckedChange={setSnapshot} disabled={saving} />
              <Label htmlFor={snapshotId} className="grid gap-0.5">
                {t("installed.snapshot")}
                <span className="text-xs font-normal text-muted-foreground">{t("installed.snapshotText")}</span>
              </Label>
            </div>
          ) : (
            <p className="text-muted-foreground">{t("installed.noSnapshot")}</p>
          )}
        </div>
      )}
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" onClick={onClose}>
          {notice ? common("close") : common("cancel")}
        </Button>
        {!notice && (
          <Button disabled={!version || same || saving} onClick={() => void apply()}>
            {saving && <CubeSpinner />}
            {saving ? t(snapshot ? "installed.snapping" : "installed.applying") : t("installed.apply")}
          </Button>
        )}
      </DialogFooter>
    </>
  );
}
