import type { PageProps } from "@volt/api";
import { useEffect } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { AccountStep } from "@/components/setup/steps/account";
import { LockedStep } from "@/components/setup/steps/locked";
import { Story } from "@/components/setup/story/story";
import { Wizard } from "@/components/setup/wizard";

export const metadata = { title: "Set up", robots: { index: false }, referrer: "no-referrer" };

/** The first page of a new instance: the story, the first account, then one page for each thing to set up. */
export default function SetupPage({ data, searchParams }: PageProps<"/setup">) {
  const t = useTranslations("setup.story");
  const router = useRouter();
  const { stage, wizard } = data;
  const error = data.error ?? undefined;
  const coded = typeof searchParams.code === "string";
  // The browser keeps the code in a cookie now; the address bar and its history need not.
  useEffect(() => {
    if (coded && stage !== "locked") router.replace("/setup");
  }, [coded, stage]);
  if (stage === "locked") return <LockedStep wrong={data.wrongCode} />;
  if (stage === "wizard" && wizard) return <Wizard wizard={wizard} error={error} />;
  if (searchParams.at === "account" || error) return <AccountStep providers={data.providers} error={error} onBack={() => router.push("/setup")} />;
  return <Story action={t("start")} onDone={() => router.push("/setup?at=account")} />;
}
