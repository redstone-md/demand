import { enterSetupCode } from "@volt/api";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import { CommandBlock } from "@/components/machines/command-block";

import { Frame } from "../frame";
import { Glass } from "../stage/cards";
import { TopBar } from "../top-bar";

/** A new instance opened without its link: it asks for the code, and says where to find it. */
export function LockedStep({ wrong }: { wrong: boolean }) {
  const t = useTranslations("setup.locked");
  return (
    <Frame
      id="locked"
      title={t("title")}
      text={t("text")}
      header={<TopBar />}
      scene={{ picture: "ocean", state: "asleep" }}
      stage={
        <Glass className="text-center">
          <p aria-hidden="true" className="font-mono text-lg tracking-widest text-white/80 @4xl/setup:text-2xl">
            ••••-••••-••••-••••
          </p>
        </Glass>
      }
    >
      <div data-part="" className="grid gap-6">
        {wrong && (
          <p role="alert" className="text-sm text-danger">
            {t("wrong")}
          </p>
        )}
        <ActionForm action={enterSetupCode} submit={t("submit")} block fields={[{ name: "code", label: t("code"), autoComplete: "off" }]} />
        <div className="grid gap-2 rounded-2xl border bg-card p-4">
          <h2 className="text-sm font-medium">{t("whereTitle")}</h2>
          <p className="text-sm text-muted-foreground">{t("where")}</p>
          <CommandBlock command="docker logs demand-control-1" />
        </div>
      </div>
    </Frame>
  );
}
