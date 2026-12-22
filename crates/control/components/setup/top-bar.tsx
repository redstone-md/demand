import type { ReactNode } from "react";

import { Brand } from "@/components/site/brand";
import { LocaleSwitcher } from "@/components/site/locale-switcher";

/** The brand and the language over the setup's pages; `children` go between them. */
export function TopBar({ children, action }: { children?: ReactNode; action?: ReactNode }) {
  return (
    <header className="flex h-16 shrink-0 items-center gap-3 px-5 @2xl/setup:px-8">
      <Brand className="pointer-events-none" />
      <div className="flex min-w-0 flex-1 justify-center">{children}</div>
      {action}
      <LocaleSwitcher />
    </header>
  );
}
