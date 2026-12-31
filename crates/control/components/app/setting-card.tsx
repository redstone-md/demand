import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

/** The frame of a card, for a form that is one itself. */
export const settingCard = "@container flex min-w-0 flex-col rounded-2xl border bg-card [&[hidden]]:hidden";

interface HeaderProps {
  title: string;
  description?: ReactNode;
  icon?: LucideIcon;
  /** A button at the right, such as one that adds a row. */
  action?: ReactNode;
}

/** What a card is about; the same on every card of the settings. */
export function SettingHeader({ title, description, icon: Icon, action }: HeaderProps) {
  return (
    <header className="flex min-w-0 gap-3">
      {Icon && (
        <span className="grid size-9 shrink-0 place-items-center rounded-lg border bg-muted/60" aria-hidden="true">
          <Icon className="size-4" />
        </span>
      )}
      <div className="min-w-0 flex-1 space-y-1 self-center">
        <div className="flex items-center justify-between gap-3 [&>:last-child:not(h2)]:shrink-0">
          <h2 className="min-w-0 text-sm font-semibold">{title}</h2>
          {action}
        </div>
        {description && <p className="max-w-3xl text-sm leading-relaxed text-pretty text-muted-foreground">{description}</p>}
      </div>
    </header>
  );
}

interface SettingCardProps extends HeaderProps {
  /** Marks a card that deletes things. */
  danger?: boolean;
  hidden?: boolean;
  className?: string;
  children?: ReactNode;
}

/** One subject of a settings page: its meaning on top, its controls below. A page is a grid of these. */
export function SettingCard({ danger, hidden, className, children, ...header }: SettingCardProps) {
  return (
    <section hidden={hidden} className={cn(settingCard, "gap-5 p-5", danger && "border-destructive/40", className)}>
      <SettingHeader {...header} />
      {children && <div className="grid min-w-0 gap-4">{children}</div>}
    </section>
  );
}

/** The grid of cards in one section; a lone card takes the whole row. */
export function SettingGrid({ hidden, className, children }: { hidden?: boolean; className?: string; children: ReactNode }) {
  return (
    <div hidden={hidden} className={cn("grid gap-3.5 [&[hidden]]:hidden @3xl:grid-cols-2 @3xl:*:only:col-span-2", className)}>
      {children}
    </div>
  );
}
