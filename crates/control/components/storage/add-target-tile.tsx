import { addStorageTarget, type OwnerChoice } from "@volt/api";
import { Cloud, HardDrive, Plus } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { ActionForm } from "@/components/forms/action-form";
import { useOwnerFields } from "@/components/team/owners";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

/** Forms for the kinds of storage Demand writes to now: an S3-compatible bucket or a folder on the machine.
 * `owners` are the accounts the target can go to. */
export function AddTargetTile({ owners }: { owners: OwnerChoice[] }) {
  const t = useTranslations("storage.add");
  const kinds = useTranslations("storage.kinds");
  const owner = useOwnerFields(owners);
  const name = { name: "name", label: t("name"), hint: t("nameHint") };
  return (
    <BentoTile title={t("title")} icon={Plus}>
      <Tabs defaultValue="s3" className="gap-4">
        <TabsList aria-label={t("kinds")} className="w-full @max-sm:[&_svg]:hidden @max-2xs:[&_button]:px-1 @max-2xs:[&_button]:text-xs">
          <TabsTrigger value="s3">
            <Cloud aria-hidden="true" /> {kinds("s3")}
          </TabsTrigger>
          <TabsTrigger value="local">
            <HardDrive aria-hidden="true" /> {kinds("local")}
          </TabsTrigger>
        </TabsList>
        <TabsContent value="s3">
          <ActionForm
            action={addStorageTarget}
            submit={t("submit")}
            columns={2}
            hidden={{ kind: "s3" }}
            fields={[
              ...owner,
              name,
              { name: "endpoint", label: t("endpoint"), hint: t("endpointHint"), type: "url", required: false },
              { name: "region", label: t("region"), hint: t("regionHint"), required: false },
              { name: "bucket", label: t("bucket") },
              { name: "prefix", label: t("prefix"), hint: t("prefixHint"), required: false },
              { name: "accessKeyId", label: t("accessKeyId"), autoComplete: "off" },
              { name: "secret", label: t("secret"), type: "password", autoComplete: "off" },
            ]}
          />
        </TabsContent>
        <TabsContent value="local">
          <ActionForm
            action={addStorageTarget}
            submit={t("submit")}
            columns={2}
            hidden={{ kind: "local" }}
            fields={[...owner, name, { name: "path", label: t("path"), hint: t("pathHint"), defaultValue: "/var/backups/demand" }]}
          />
        </TabsContent>
      </Tabs>
      <p className="text-xs leading-relaxed text-muted-foreground">{t("lead")}</p>
    </BentoTile>
  );
}
