import { HardDrive } from "lucide-react";

import { DomainEmptyPage } from "@/components/app/domain-empty-page";

export const metadata = { title: "Storage" };

export default function StoragePage() {
  return <DomainEmptyPage namespace="storage" icon={HardDrive} doc="storage" />;
}
