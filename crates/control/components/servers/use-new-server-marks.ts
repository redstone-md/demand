import { useTranslations } from "use-intl";

import type { StepMark } from "@/components/forms/stepper";

const FORM_STEPS = ["name", "memory", "game", "place", "ready"] as const;

export type NewServerStep = (typeof FORM_STEPS)[number];

/** The steps of a new server: its game, for some games the server program, then those of the form. */
export function useNewServerMarks(family?: string | null, steps: readonly NewServerStep[] = FORM_STEPS): StepMark[] {
  const t = useTranslations("servers.new.steps");
  return [
    { id: "pick", label: t("pick"), href: "/servers/new" },
    ...(family ? [{ id: "edition", label: t("edition"), href: `/servers/new/in/${family}` }] : []),
    ...FORM_STEPS.filter((id) => steps.includes(id)).map((id) => ({ id, label: t(`${id}.label`) })),
  ];
}
