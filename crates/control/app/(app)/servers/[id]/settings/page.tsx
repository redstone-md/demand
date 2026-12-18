import { deleteServer, type PageProps } from "@volt/api";
import { Trash2, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { TileEmpty } from "@/components/app/bento-tile";
import { ServerDomainField } from "@/components/domains/server-domain-field";
import { FormSection } from "@/components/forms/form-section";
import { BridgeSettingsForm } from "@/components/servers/bridge-form";
import { GeneralSettingsForm } from "@/components/servers/server-form";
import { ServerShell } from "@/components/servers/server-shell";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Server settings" };

/** Name, image and memory of a server, its optional bridge, and its deletion. */
export default function ServerSettingsPage({ data }: PageProps<"/servers/[id]/settings">) {
  const t = useTranslations("servers");
  const { server, egg } = data;
  return (
    <ServerShell server={server} egg={egg} tab="settings">
      <div className="rounded-2xl border bg-card p-5 sm:p-6">
        {egg ? (
          <GeneralSettingsForm egg={egg} memory={data.memory} ports={data.ports} idle={data.idle} machines={data.machines} cloud={data.cloud ?? null} server={server} />
        ) : (
          <TileEmpty>{t("detail.eggGone")}</TileEmpty>
        )}
      </div>
      {data.domain && (
        <div className="rounded-2xl border bg-card p-5 sm:p-6">
          <ServerDomainField serverId={server.id} panel={data.domain} />
        </div>
      )}
      <div className="rounded-2xl border bg-card p-5 sm:p-6">
        <BridgeSettingsForm server={server} panel={data.bridge} machines={data.machines} ports={data.ports} />
      </div>
      {server.capabilities.includes("server.create_delete") && (
      <div className="rounded-2xl border border-destructive/40 bg-card p-5 sm:p-6">
        <FormSection title={t("sections.danger.title")} description={t("sections.danger.text")} icon={TriangleAlert}>
          <Form action={deleteServer} className="flex flex-wrap items-center justify-between gap-4">
            <input type="hidden" name="id" value={server.id} />
            <p className="max-w-md text-sm text-muted-foreground">{t("sections.danger.delete", { name: server.name })}</p>
            <Button type="submit" variant="outline" className="text-danger hover:bg-destructive/15 hover:text-foreground">
              <Trash2 /> {t("detail.delete")}
            </Button>
          </Form>
        </FormSection>
      </div>
      )}
    </ServerShell>
  );
}
