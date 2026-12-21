import type { ReactNode } from "react";

import { PageHeader } from "@/components/app/page-header";

interface PageProps {
  /** With a title the page starts with the standard header; pages with their own header leave it out. */
  title?: string;
  description?: string;
  /** Buttons or a count at the right of the title. */
  actions?: ReactNode;
  children: ReactNode;
}

/** The frame of every signed-in page: the shell's full width and one gap between blocks, so left and right edges line up across pages. */
export function Page({ title, description, actions, children }: PageProps) {
  return (
    <div className="flex w-full min-w-0 flex-col gap-6">
      {title && <PageHeader title={title} description={description} actions={actions} />}
      {children}
    </div>
  );
}
