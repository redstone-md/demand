import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { FormSection } from "@/components/forms/form-section";
import { cn } from "@/lib/utils";

interface SettingsSectionProps {
  title: string;
  description: string;
  icon: LucideIcon;
  danger?: boolean;
  children: ReactNode;
}

/** One category of the settings in its own card: what it is on the left, its controls on the right. */
export function SettingsSection({ title, description, icon, danger, children }: SettingsSectionProps) {
  return (
    <div className={cn("rounded-2xl border bg-card p-5 @xl:p-6", danger && "border-destructive/40")}>
      <FormSection title={title} description={description} icon={icon}>
        {children}
      </FormSection>
    </div>
  );
}
