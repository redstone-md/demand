import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Brand } from "@/components/site/brand";
import { LocaleSwitcher } from "@/components/site/locale-switcher";
import { GameWall } from "@/components/scene/game-wall";

/** Split screen of the sign-in pages: the form on the left, a turning wall of games on the right. */
export function AuthShell({ children }: { children: ReactNode }) {
  const t = useTranslations("auth");
  return (
    <div className="grid min-h-dvh lg:grid-cols-2">
      <div className="flex flex-col px-6 py-8 sm:px-12">
        <div className="flex items-center justify-between gap-4">
          <Brand />
          <LocaleSwitcher />
        </div>
        <div className="flex flex-1 items-center justify-center py-12">
          <div className="w-full max-w-sm">{children}</div>
        </div>
      </div>
      <aside className="relative hidden overflow-hidden border-l lg:block">
        <GameWall className="absolute inset-x-0 top-[12%] h-[58%]" />
        <blockquote className="absolute inset-x-12 bottom-12 space-y-2">
          <p className="text-2xl font-medium tracking-tight text-balance">{t("quote")}</p>
          <footer className="text-sm text-muted-foreground">{t("quoteFooter")}</footer>
        </blockquote>
      </aside>
    </div>
  );
}
