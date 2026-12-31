import { saveWakeList, type ServerView, type WakeListPanel, type Wakers } from "@volt/api";
import { UserRoundCheck } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import type { Field } from "@/components/forms/use-action-form";

/** Whose join starts a sleeping server: anybody's, that of players on the game's whitelist, or of those listed here. */
export function WakeList({ server, panel }: { server: ServerView; panel: WakeListPanel }) {
  const t = useTranslations("servers.wakeList");
  const steam = panel.ids === "steam_ids";
  const choices: Wakers[] = steam ? ["anyone", "listed"] : ["anyone", "whitelist", "listed"];
  const hints: Record<Wakers, string> = {
    anyone: t("anyoneHint"),
    whitelist: panel.wakers === "whitelist" ? t("whitelistKnown", { count: panel.whitelisted }) : t("whitelistHint"),
    listed: t(steam ? "listedSteamHint" : "listedHint"),
  };
  const fields: Field[] = [
    {
      name: "wakers",
      label: t("who"),
      type: "cards",
      options: choices.map((value) => ({ value, label: t(value), hint: hints[value] })),
      defaultValue: panel.wakers,
    },
    {
      name: "players",
      label: t(steam ? "steamIds" : "names"),
      hint: t(steam ? "steamIdsHint" : "namesHint"),
      type: "textarea",
      rows: 4,
      required: false,
      defaultValue: panel.listed.join("\n"),
    },
  ];
  return (
    <ActionForm
      action={saveWakeList}
      hidden={{ id: server.id }}
      submit={t("save")}
      card
      // The list matters only to the choice that uses it.
      className="[&:not(:has([value=listed]:checked))_div:has(>textarea)]:hidden"
      groups={[{ id: "wakers", title: t("title"), description: t(steam ? "textSteam" : "text"), icon: UserRoundCheck, fields }]}
    >
      {panel.outdated && <p className="rounded-xl border bg-muted/40 px-4 py-3 text-sm">{t("outdated")}</p>}
    </ActionForm>
  );
}
