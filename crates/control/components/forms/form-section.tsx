import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { SettingHeader } from "@/components/app/setting-card";
import { cn } from "@/lib/utils";

interface FormSectionProps {
  title: string;
  description?: string;
  icon?: LucideIcon;
  className?: string;
  /** Kept in its form but not shown. */
  hidden?: boolean;
  /** The title above the fields instead of beside them. */
  stacked?: boolean;
  /** A field in here failed the browser's check. */
  onInvalid?: () => void;
  children: ReactNode;
}

/** One category of a settings form: its title and meaning on the left, its fields on the right. */
export function FormSection({ title, description, icon: Icon, className, hidden, stacked, onInvalid, children }: FormSectionProps) {
  if (stacked) {
    return (
      <section hidden={hidden} onInvalidCapture={onInvalid} className={cn("grid gap-5 [&[hidden]]:hidden", className)}>
        <SettingHeader title={title} description={description} icon={Icon} />
        <div className="@container min-w-0">{children}</div>
      </section>
    );
  }
  return (
    <section
      hidden={hidden}
      onInvalidCapture={onInvalid}
      className={cn(
        "grid gap-x-10 gap-y-5 border-b py-6 first:pt-0 last:border-b-0 last:pb-0 @3xl:grid-cols-[minmax(0,16rem)_minmax(0,1fr)] [&[hidden]]:hidden",
        className,
      )}
    >
      <header className="flex flex-col gap-2">
        <div className="flex items-center gap-3">
          {Icon && (
            <span className="grid size-9 shrink-0 place-items-center rounded-lg border bg-muted/60" aria-hidden="true">
              <Icon className="size-4" />
            </span>
          )}
          <h2 className="min-w-0 text-sm font-semibold">{title}</h2>
        </div>
        {description && <p className="text-sm leading-relaxed text-muted-foreground">{description}</p>}
      </header>
      <div className="@container min-w-0">{children}</div>
    </section>
  );
}
