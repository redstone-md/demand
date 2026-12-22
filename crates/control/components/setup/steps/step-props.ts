import type { SetupStep, WizardView } from "@volt/api";
import type { ReactNode } from "react";

/** What every page after the account gets. */
export interface StepProps {
  wizard: WizardView;
  header: ReactNode;
  go: (step: SetupStep) => void;
}
