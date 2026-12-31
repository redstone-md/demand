import { setLauncherPicture, type Look, type LookPicture } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { PictureField } from "@/components/launcher/picture-field";
import { useNotify } from "@/components/servers/plugins/toasts";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const PICTURES = [
  { name: "logo", field: "logoUrl", limit: 1024 * 1024 },
  { name: "background", field: "backgroundUrl", limit: 4 * 1024 * 1024 },
] as const;

/** The logo and the wallpaper of the launcher. */
export function LookPictures({ look, onPictures }: { look: Look; onPictures: (look: Look) => void }) {
  const t = useTranslations("launcher.studio.look");
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [pending, setPending] = useState<LookPicture>();
  const put = async (picture: LookPicture, file?: File) => {
    setPending(picture);
    try {
      onPictures(await setLauncherPicture({ picture, ...(file && { file }) }));
    } catch (failure) {
      notify({ title: actionMessage(failure, "file") ?? actionMessage(failure) ?? "", variant: "destructive" });
    } finally {
      setPending(undefined);
    }
  };
  return (
    <div className="grid gap-2.5">
      {PICTURES.map(({ name, field, limit }) => (
        <PictureField
          key={name}
          label={t(name)}
          hint={t(`${name}Hint`)}
          url={look[field]}
          limit={limit}
          logo={name === "logo"}
          pending={pending === name}
          disabled={pending !== undefined}
          onPick={(file) => void put(name, file)}
          onClear={() => void put(name)}
        />
      ))}
    </div>
  );
}
