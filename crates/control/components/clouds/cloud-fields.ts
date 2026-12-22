import type { CloudChoice, CloudProvider } from "@volt/api";
import { useTranslations } from "use-intl";

import type { Step } from "@/components/app/step-list";
import { CLOUD_GUIDES } from "@/components/clouds/guides";
import type { FieldProps } from "@/components/forms/form-field";

/** The fields that connect an account in `cloud`, and the steps that create its key. */
export function useCloudFields(cloud: CloudChoice): { fields: Omit<FieldProps, "error">[]; steps: Step[] } {
  const t = useTranslations("clouds.add");
  const { provider } = cloud;
  const keys: Record<CloudProvider, Omit<FieldProps, "error">[]> = {
    aws: [
      { name: "keyId", label: t("aws.keyId"), autoComplete: "off" },
      { name: "secret", label: t("aws.secret"), type: "password", autoComplete: "off" },
    ],
    gcp: [{ name: "secret", label: t("gcp.key"), hint: t("gcp.keyHint"), type: "textarea", rows: 8 }],
  };
  return {
    fields: [
      { name: "name", label: t("name"), hint: t(`${provider}.nameHint`) },
      { name: "region", label: t("region"), hint: t("regionHint"), options: cloud.regions.map((region) => ({ value: region, label: region })) },
      ...keys[provider],
    ],
    steps: CLOUD_GUIDES[provider].map(({ id, icon }) => ({
      id,
      icon,
      title: t(`${provider}.steps.${id}.title` as "aws.steps.key.title"),
      text: t(`${provider}.steps.${id}.text` as "aws.steps.key.text"),
    })),
  };
}
