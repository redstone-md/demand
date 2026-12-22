import { finishSetup, goToSetupStep, type SetupStep, type WizardView } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";

import { Rail, STEPS } from "./rail";
import { BackupsStep } from "./steps/backups";
import { DoneStep } from "./steps/done";
import { ExtrasStep } from "./steps/extras";
import { FirstServerStep } from "./steps/first-server";
import { MachinesStep } from "./steps/machines";
import { TopBar } from "./top-bar";

const PAGES = { machine: MachinesStep, backups: BackupsStep, extras: ExtrasStep, server: FirstServerStep, done: DoneStep };

/** The pages after the account. The page is remembered by the server, so another device goes on from here. */
export function Wizard({ wizard, error }: { wizard: WizardView; error?: string }) {
  const t = useTranslations("setup");
  const [step, setStep] = useState<SetupStep>(wizard.step);
  const [reached, setReached] = useState(STEPS.indexOf(wizard.step));
  const go = (next: SetupStep) => {
    setStep(next);
    setReached((far) => Math.max(far, STEPS.indexOf(next)));
    // Forgetting the page only costs a click after a reload.
    goToSetupStep({ step: next }).catch(() => undefined);
  };
  const Page = PAGES[step];
  return (
    <Page
      wizard={wizard}
      error={error}
      go={go}
      header={
        <TopBar
          action={
            step !== "done" && (
              <Button type="button" variant="ghost" size="sm" className="@max-2xl/setup:hidden" onClick={() => void finishSetup({ next: null })}>
                {t("later")}
              </Button>
            )
          }
        >
          <Rail step={step} reached={reached} onStep={go} />
        </TopBar>
      }
    />
  );
}
