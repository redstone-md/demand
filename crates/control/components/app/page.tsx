import type { ReactNode } from "react";

import { PageHeader } from "@/components/app/page-header";
import { cn } from "@/lib/utils";

interface PageProps {
  /** With a title the page starts with the standard header; pages with their own header leave it out. */
  title?: string;
  description?: string;
  /** Buttons or a count at the right of the title. */
  actions?: ReactNode;
  /** The page takes exactly the window's height and its panels scroll by themselves, as a console does. */
  fill?: boolean;
  children: ReactNode;
}

/** The frame of every signed-in page: the shell's full width and one gap between blocks, so left and right edges line up across pages. */
export function Page({ title, description, actions, fill, children }: PageProps) {
  return (
    <div data-fill={fill || undefined} className={cn("flex w-full min-w-0 flex-col", fill ? "gap-3.5 tall:h-full" : "gap-6")}>
      {title && <PageHeader title={title} description={description} actions={actions} />}
      {children}
    </div>
  );
}
