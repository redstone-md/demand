import { Boxes } from "lucide-react";

import { DomainEmptyPage } from "@/components/app/domain-empty-page";

export const metadata = { title: "Servers" };

export default function ServersPage() {
  return <DomainEmptyPage namespace="servers" icon={Boxes} doc="servers" />;
}
