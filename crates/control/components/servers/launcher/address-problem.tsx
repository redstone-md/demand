import type { LauncherView } from "@volt/api";
import { TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

/** Why the launcher cannot reach the panel at its address; nothing when it can. */
export function AddressProblem({ problem }: { problem?: LauncherView["problem"] }) {
  const t = useTranslations("launcher.address");
  if (!problem) return null;
  return (
    <p className="flex items-start gap-2 rounded-xl border border-chart-4/30 bg-chart-4/10 px-4 py-3 text-left text-sm">
      <TriangleAlert className="mt-0.5 size-4 shrink-0 text-chart-4" aria-hidden="true" /> {t(problem)}
    </p>
  );
}
