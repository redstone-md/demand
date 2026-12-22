import { addCloudAccount, type CloudChoice } from "@volt/api";
import { useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { StepList } from "@/components/app/step-list";
import { useCloudFields } from "@/components/clouds/cloud-fields";
import { ActionForm } from "@/components/forms/action-form";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";

import { Footer } from "../footer";
import { Frame, type SceneLook } from "../frame";
import { Glass } from "../stage/cards";

interface AddCloudProps {
  clouds: CloudChoice[];
  header: ReactNode;
  scene: SceneLook;
  onBack: () => void;
}

/** The key of a cloud account, with the steps to get it where the picture was. */
export function AddCloud({ clouds, header, scene, onBack }: AddCloudProps) {
  const t = useTranslations("setup.cloud");
  const providers = useTranslations("clouds.provider");
  const [cloud, setCloud] = useState(clouds[0]);
  const { fields, steps } = useCloudFields(cloud);
  return (
    <Frame
      id="cloud"
      title={t("title")}
      text={t("text")}
      header={header}
      scene={scene}
      stage={
        <>
          <p className="text-lg font-semibold text-white @4xl/setup:hidden">{providers(cloud.provider)}</p>
          <Glass className="max-h-full max-w-lg overflow-y-auto p-0 max-@4xl/setup:hidden @4xl/setup:p-0">
            <StepList title={t("guide")} steps={steps} className="border-0 bg-transparent text-white [&_p]:text-white/75" />
          </Glass>
        </>
      }
      footer={<Footer onBack={onBack} />}
    >
      <div data-part="" className="grid gap-4">
        <Tabs value={cloud.provider} onValueChange={(value) => setCloud(clouds.find((choice) => choice.provider === value) ?? cloud)}>
          <TabsList aria-label={t("provider")} className="w-full">
            {clouds.map((choice) => (
              <TabsTrigger key={choice.provider} value={choice.provider}>
                {providers(choice.provider)}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        <ActionForm key={cloud.provider} action={addCloudAccount} submit={t("submit")} hidden={{ provider: cloud.provider, next: "/setup" }} block fields={fields} />
        <StepList title={t("guide")} steps={steps} className="@4xl/setup:hidden" />
      </div>
    </Frame>
  );
}
