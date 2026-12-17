import { Library } from "lucide-react";

import { DomainEmptyPage } from "@/components/app/domain-empty-page";

export const metadata = { title: "Libraries" };

export default function LibrariesPage() {
  return <DomainEmptyPage namespace="libraries" icon={Library} doc="servers" />;
}
