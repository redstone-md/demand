import { addStorageTarget, type DriveOption, type Notice } from "@volt/api";
import { ExternalLink } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useLocale, useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import { PasteDrivePanel } from "@/components/storage/paste-drive-panel";
import { Button } from "@/components/ui/button";

import { Footer } from "../footer";
import { Frame, type SceneLook } from "../frame";

interface AddProps {
  header: ReactNode;
  scene: SceneLook;
  stage: ReactNode;
  onBack: () => void;
  /** The place was added; the page reads it again. */
  onDone: () => void;
}

/** A folder the agent keeps on its own disk; it survives an update of the agent. */
const FOLDER = "/var/lib/demand-agent/backups";

function Added({ onDone }: { onDone: () => void }) {
  // onDone may return a promise, which an effect must not.
  useEffect(() => void onDone(), []);
  return null;
}
const added = (onDone: () => void) => (_: Notice) => <Added onDone={onDone} />;

export function AddFolder({ onBack, onDone, ...frame }: AddProps) {
  const t = useTranslations("setup.backups");
  const form = useTranslations("storage.add");
  return (
    <Frame {...frame} id="folder" title={t("local.title")} text={t("local.text")} footer={<Footer onBack={onBack} />}>
      <div data-part="">
        <ActionForm
          action={addStorageTarget}
          submit={t("submit")}
          block
          hidden={{ kind: "local", name: t("local.name") }}
          fields={[{ name: "path", label: form("path"), defaultValue: FOLDER }]}
          result={added(onDone)}
        />
      </div>
    </Frame>
  );
}

export function AddBucket({ onBack, onDone, ...frame }: AddProps) {
  const t = useTranslations("setup.backups");
  const form = useTranslations("storage.add");
  return (
    <Frame {...frame} id="bucket" title={t("s3.title")} text={t("s3.text")} footer={<Footer onBack={onBack} />}>
      <div data-part="">
        <ActionForm
          action={addStorageTarget}
          submit={t("submit")}
          columns={2}
          block
          hidden={{ kind: "s3" }}
          fields={[
            { name: "bucket", label: form("bucket") },
            { name: "name", label: form("name") },
            { name: "endpoint", label: form("endpoint"), hint: form("endpointHint"), type: "url", required: false },
            { name: "region", label: form("region"), hint: form("regionHint"), required: false },
            { name: "accessKeyId", label: form("accessKeyId"), autoComplete: "off" },
            { name: "secret", label: form("secret"), type: "password", autoComplete: "off" },
          ]}
          result={added(onDone)}
        />
      </div>
    </Frame>
  );
}

/** A drive that asks for permission on its own page, then comes back or has its address pasted. */
export function AddDrive({ drive, onBack, onDone: _, ...frame }: AddProps & { drive: DriveOption }) {
  const t = useTranslations("setup.backups");
  const kinds = useTranslations("storage.kinds");
  const locale = useLocale();
  const [opened, setOpened] = useState(false);
  const name = kinds(drive.kind);
  const href = `${drive.connectPath}?${new URLSearchParams({ locale, next: "/setup" })}`;
  return (
    <Frame {...frame} id="drive" title={t("connect", { name })} text={drive.paste ? t("paste") : t("drive")} footer={<Footer onBack={onBack} />}>
      <div data-part="" className="grid gap-4">
        <Button asChild size="lg" variant={opened ? "outline" : "default"} className="h-11">
          {/* A full page load: the route leads to the provider. */}
          <a href={href} {...(drive.paste && { target: "_blank", rel: "noopener noreferrer", onClick: () => setOpened(true) })}>
            {t("openDrive", { name })} <ExternalLink />
          </a>
        </Button>
        {drive.paste && opened && <PasteDrivePanel drive={drive.kind} owner="" onClose={onBack} />}
      </div>
    </Frame>
  );
}
