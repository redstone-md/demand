import type { User } from "@volt/api";
import type { LayoutProps } from "volt-rs";
import { useData } from "volt-rs/navigation";

import { AppShell } from "@/components/app/app-shell";
import { appNav } from "@/lib/nav";

/** Layouts have no loader of their own: every page here returns `viewer`, the tabs of a server inside `detail`. */
interface PageData {
  viewer?: User;
  detail?: { viewer?: User };
}

export default function AppLayout({ children }: LayoutProps) {
  const data = useData<PageData | undefined>();
  return (
    <AppShell groups={appNav} viewer={data?.viewer ?? data?.detail?.viewer}>
      {children}
    </AppShell>
  );
}
