import type { LauncherView, Scene } from "@volt/api";
import { useId } from "react";
import { useTranslations } from "use-intl";

import { PictureTile } from "@/components/app/picture-tile";
import { cardOf, SCENES, sceneWide } from "@/components/launcher/scenes";

interface ScenePickerProps {
  view: LauncherView;
  disabled: boolean;
  onPick: (scene: Scene | "banner") => void;
}

/** What players see behind the server in the launcher. */
export function ScenePicker({ view, disabled, onPick }: ScenePickerProps) {
  const t = useTranslations("launcher.scene");
  const id = useId();
  const picture = (src: string) => <img src={src} alt="" loading="lazy" className="size-full object-cover" />;
  return (
    <div role="group" aria-labelledby={`${id}-title`} aria-describedby={`${id}-hint`} className="grid min-w-0 gap-2.5">
      <div className="grid gap-0.5">
        <p id={`${id}-title`} className="text-sm leading-none font-medium">
          {t("title")}
        </p>
        <p id={`${id}-hint`} className="text-xs text-muted-foreground">
          {t("hint")}
        </p>
      </div>
      <ul className="grid grid-cols-3 gap-2.5 @xl:grid-cols-6">
        <PictureTile label={t(view.banner?.bannerUrl ? "banner" : "automatic")} active={!view.scene} disabled={disabled} className="aspect-[8/5]" onPick={() => onPick("banner")}>
          {view.banner && picture(cardOf(view.banner))}
        </PictureTile>
        {SCENES.map((scene) => (
          <PictureTile key={scene} label={t(scene)} active={view.scene === scene} disabled={disabled} className="aspect-[8/5]" onPick={() => onPick(scene)}>
            {picture(sceneWide(scene))}
          </PictureTile>
        ))}
      </ul>
    </div>
  );
}
