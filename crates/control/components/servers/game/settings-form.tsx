import { updateServerVariables, type EggForm, type ServerView, type SettingGroup } from "@volt/api";
import { ArrowDownToLine, Lock, MapIcon, Network, SlidersHorizontal, Swords, Tag, UserLock, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import { Pane, SettingsPanes, type PaneMark } from "@/components/app/settings-panes";
import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { useWords } from "@/components/games/words";
import { editableSettings, SETTING_GROUPS, settingField } from "@/components/servers/game/setting-fields";
import { LockedVariables } from "@/components/servers/locked-variables";

const ICONS: Record<SettingGroup, LucideIcon> = {
  main: Tag,
  access: UserLock,
  world: MapIcon,
  rules: Swords,
  network: Network,
  updates: ArrowDownToLine,
  advanced: SlidersHorizontal,
};

/** The settings of the game by section; what only an admin changes is a section of its own. */
export function GameSettingsForm({ egg, server }: { egg: EggForm; server: ServerView }) {
  const t = useTranslations("servers");
  const words = useWords();
  const editable = editableSettings(egg);
  const locked = egg.variables.filter((variable) => !variable.editable);
  const groups = SETTING_GROUPS.map(
    (id): FieldGroup => ({
      id,
      title: t(`sections.game.groups.${id}.title`),
      description: t(`sections.game.groups.${id}.text`),
      icon: ICONS[id],
      columns: 2,
      fields: editable.filter((variable) => variable.group === id).map((variable) => settingField(variable, words)),
    }),
  ).filter((group) => group.fields.length > 0);
  const panes: PaneMark[] = groups.map(({ id, title }) => ({ id, label: title, icon: ICONS[id as SettingGroup] }));
  if (locked.length > 0) panes.push({ id: "locked", label: t("sections.locked.title"), icon: Lock });
  return (
    <SettingsPanes label={t("tabs.game")} name={`game:${server.id}`} panes={panes}>
      {(open, onOpen) => (
        <>
          <div hidden={open === "locked"} className="flex min-h-0 flex-1 flex-col [&[hidden]]:hidden">
            <ActionForm action={updateServerVariables} groups={groups} only={open === "locked" ? groups[0].id : open} onGroup={onOpen} hidden={{ id: server.id }} submit={t("form.save")} note={t("sections.game.note")} />
          </div>
          <Pane open={open === "locked"}>
            <LockedVariables variables={locked} />
          </Pane>
        </>
      )}
    </SettingsPanes>
  );
}
