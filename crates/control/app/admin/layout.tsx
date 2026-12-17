import type { User } from "@volt/api";
import type { LayoutProps } from "volt-rs";
import { useData } from "volt-rs/navigation";

import { AppShell } from "@/components/app/app-shell";
import { adminNav, appNav } from "@/lib/nav";

export default function AdminLayout({ children }: LayoutProps) {
  const data = useData<{ viewer?: User } | undefined>();
  return (
    <AppShell groups={[adminNav, ...appNav]} viewer={data?.viewer}>
      {children}
    </AppShell>
  );
}
