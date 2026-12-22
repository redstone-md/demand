import type { MachineView } from "@volt/api";
import { DoorOpen } from "lucide-react";
import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

/** Marks the machine where servers get their public address. */
export function EntranceBadge({ machine }: { machine: MachineView }) {
  const t = useTranslations("machines.entrance");
  if (!machine.entrance?.open) return null;
  return (
    <Badge variant="outline" className="gap-1">
      <DoorOpen aria-hidden="true" />
      {t("badge")}
    </Badge>
  );
}
