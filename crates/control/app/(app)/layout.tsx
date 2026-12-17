import type { User } from "@volt/api";
import type { LayoutProps } from "volt-rs";
import { useData } from "volt-rs/navigation";

import { AppShell } from "@/components/app/app-shell";
import { appNav } from "@/lib/nav";

// Layouts have no loader of their own: every page under this group returns `viewer` from its loader.
export default function AppLayout({ children }: LayoutProps) {
  const data = useData<{ viewer?: User } | undefined>();
  return (
    <AppShell groups={appNav} viewer={data?.viewer}>
      {children}
    </AppShell>
  );
}
