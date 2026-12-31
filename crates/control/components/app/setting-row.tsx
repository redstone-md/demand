import { MoreVertical } from "lucide-react";
import type { ReactNode } from "react";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";

/** Rows of one card, with a line between them instead of a frame around each. */
export function SettingRows({ children }: { children: ReactNode }) {
  return <ul className="divide-y rounded-xl border">{children}</ul>;
}

interface SettingRowProps {
  title: ReactNode;
  /** Beside the title, such as a state. */
  badge?: ReactNode;
  detail?: ReactNode;
  /** Buttons at the right. */
  children?: ReactNode;
}

/** One thing in a card's list: what it is, what is known about it, and what can be done with it. */
export function SettingRow({ title, badge, detail, children }: SettingRowProps) {
  return (
    <li className="flex min-h-14 min-w-0 items-center gap-2 py-2.5 pr-2 pl-4">
      <div className="min-w-0 flex-1 space-y-0.5">
        <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm font-medium">
          {title}
          {badge}
        </div>
        {detail && <div className="text-xs leading-relaxed break-words text-muted-foreground">{detail}</div>}
      </div>
      {children}
    </li>
  );
}

/** The menu at the end of a row; it turns into a spinner while an action of the row runs. */
export function RowMenu({ label, busy, children }: { label: string; busy: boolean; children: ReactNode }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" disabled={busy} aria-label={label}>
          {busy ? <CubeSpinner /> : <MoreVertical />}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">{children}</DropdownMenuContent>
    </DropdownMenu>
  );
}
