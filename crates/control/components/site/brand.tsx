import Link from "volt-rs/link";
import { Power } from "lucide-react";

import { cn } from "@/lib/utils";

/** The product mark: links home. */
export function Brand({ className }: { className?: string }) {
  return (
    <Link href="/" className={cn("flex items-center gap-2 font-semibold tracking-tight", className)}>
      <span className="grid size-7 place-items-center rounded-lg bg-primary text-primary-foreground">
        <Power className="size-4" />
      </span>
      {"Demand"}
    </Link>
  );
}
