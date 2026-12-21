import type { PageProps } from "@volt/api";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { ConnectForm } from "@/components/clouds/connect-form";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Connect a cloud account" };

/** Connects an account of a cloud by its key, with the steps to create one. */
export default function AddCloudAccountPage({ data }: PageProps<"/clouds/new">) {
  const t = useTranslations("clouds.add");
  return (
    <Page
      title={t("title")}
      description={t("lead")}
      actions={
        <Button asChild variant="outline">
          <Link href="/clouds">
            <ArrowLeft /> {t("back")}
          </Link>
        </Button>
      }
    >
      <ConnectForm clouds={data.clouds} owners={data.owners} />
    </Page>
  );
}
