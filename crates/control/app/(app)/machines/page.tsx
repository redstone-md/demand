import { Cpu } from "lucide-react";

import { DomainEmptyPage } from "@/components/app/domain-empty-page";

export const metadata = { title: "Machines" };

export default function MachinesPage() {
  return <DomainEmptyPage namespace="machines" icon={Cpu} doc="compute" />;
}
