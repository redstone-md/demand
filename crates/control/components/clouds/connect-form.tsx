import { addCloudAccount, type CloudChoice, type OwnerChoice } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { StepList } from "@/components/app/step-list";
import { useCloudFields } from "@/components/clouds/cloud-fields";
import { ActionForm } from "@/components/forms/action-form";
import { useOwnerFields } from "@/components/team/owners";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";

/** The cloud, the form of its key, and beside it the steps to create that key. */
export function ConnectForm({ clouds, owners }: { clouds: CloudChoice[]; owners: OwnerChoice[] }) {
  const t = useTranslations("clouds.add");
  const providers = useTranslations("clouds.provider");
  const owner = useOwnerFields(owners);
  const [cloud, setCloud] = useState(clouds[0]);
  const { provider } = cloud;
  const { fields, steps } = useCloudFields(cloud);
  return (
    <div className="grid items-start gap-3.5 @4xl:grid-cols-5">
      <section className="grid gap-5 rounded-2xl border bg-card p-5 @xl:p-6 @4xl:col-span-3">
        <Tabs value={provider} onValueChange={(value) => setCloud(clouds.find((choice) => choice.provider === value) ?? cloud)}>
          <TabsList aria-label={t("provider")} className="w-full">
            {clouds.map((choice) => (
              <TabsTrigger key={choice.provider} value={choice.provider}>
                {providers(choice.provider)}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        {/* A key typed for one cloud must not stay in the form of another. */}
        <ActionForm key={provider} action={addCloudAccount} submit={t("submit")} hidden={{ provider }} fields={[...owner, ...fields]} />
      </section>
      <StepList title={t("guideTitle")} steps={steps} className="@4xl:col-span-2" />
    </div>
  );
}
