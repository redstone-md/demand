import type { DriveOption } from "@volt/api";
import { CloudCog, Database, HardDrive } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { ServerError } from "@/components/app/server-error";

import { Footer } from "../footer";
import { Frame } from "../frame";
import { Option, Ready } from "../option";
import { VaultCard } from "../stage/cards";
import { AddBucket, AddDrive, AddFolder } from "./add-storage";
import type { StepProps } from "./step-props";

type Adding = { way: "local" | "s3" } | { way: "drive"; drive: DriveOption };

/** Where worlds are saved after every stop. */
export function BackupsStep({ wizard, header, go, error }: StepProps & { error?: string }) {
  const t = useTranslations("setup.backups");
  const kinds = useTranslations("storage.kinds");
  const router = useRouter();
  const [adding, setAdding] = useState<Adding | null>(null);
  const { targets, drives } = wizard;
  const known = useRef(targets.length);
  useEffect(() => {
    if (targets.length > known.current) setAdding(null);
    known.current = targets.length;
  }, [targets.length]);

  const shared = { header, scene: { picture: "snow" as const, state: "online" as const }, stage: <VaultCard targets={targets} /> };
  const form = { ...shared, onBack: () => setAdding(null), onDone: () => router.refresh() };
  if (adding?.way === "local") return <AddFolder {...form} />;
  if (adding?.way === "s3") return <AddBucket {...form} />;
  if (adding?.way === "drive") return <AddDrive {...form} drive={adding.drive} />;
  const taken = new Set(targets.map((target) => target.kind));
  return (
    <Frame
      {...shared}
      id="backups"
      title={t("title")}
      text={t("text")}
      footer={<Footer onBack={() => go("machine")} onNext={() => go("extras")} skips={targets.length === 0} />}
    >
      <ServerError message={error} />
      <div className="grid gap-3">
        <ul className="grid gap-3 empty:hidden">
          {targets.map((target) => (
            <Ready key={target.id} icon={<HardDrive className="text-link" />} title={target.name} text={t("ready")} />
          ))}
        </ul>
        {targets.length > 0 && (
          <h2 data-part="" className="mt-1 text-sm font-medium text-muted-foreground">
            {t("add")}
          </h2>
        )}
        {drives
          .filter((drive) => drive.enabled && !taken.has(drive.kind))
          .map((drive) => (
            <Option key={drive.kind} icon={<CloudCog />} title={kinds(drive.kind)} text={t("drive")} onClick={() => setAdding({ way: "drive", drive })} />
          ))}
        {!taken.has("local") && <Option icon={<HardDrive />} title={t("local.title")} text={t("local.text")} onClick={() => setAdding({ way: "local" })} />}
        <Option icon={<Database />} title={t("s3.title")} text={t("s3.text")} onClick={() => setAdding({ way: "s3" })} />
      </div>
    </Frame>
  );
}
