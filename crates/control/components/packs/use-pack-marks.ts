import { useTranslations } from "use-intl";

import type { StepMark } from "@/components/forms/stepper";

/** The steps of a server made from a pack: its game, the pack, then the server itself. */
export function usePackMarks(game: string): StepMark[] {
  const t = useTranslations();
  return [
    { id: "pick", label: t("servers.new.steps.pick"), href: "/servers/new" },
    { id: "pack", label: t("packs.new.step"), href: `/servers/new/in/${game}/packs` },
    { id: "form", label: t("packs.new.form") },
  ];
}
