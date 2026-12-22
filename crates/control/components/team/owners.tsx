import type { OwnerChoice } from "@volt/api";
import { useId } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import type { FieldProps } from "@/components/forms/form-field";
import { Label } from "@/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";

/** The "Account" select of a create form, when the viewer manages someone else's resources too. */
export function useOwnerFields(owners: OwnerChoice[]): Omit<FieldProps, "error">[] {
  const t = useTranslations("team");
  if (owners.length < 2) return [];
  const options = owners.map((owner) => ({
    value: owner.id,
    label: owner.name,
  }));
  return [{ name: "owner", label: t("owner"), options }];
}

interface OwnerSelectProps {
  owners: OwnerChoice[];
  value: string;
  onChange: (owner: string) => void;
}

/** Picks one of the accounts the viewer manages; nothing when the viewer manages only their own. */
export function OwnerSelect({ owners, value, onChange }: OwnerSelectProps) {
  const t = useTranslations("team");
  const id = useId();
  if (owners.length < 2) return null;
  return (
    <div className="grid max-w-xs gap-2">
      <Label htmlFor={id}>{t("owner")}</Label>
      <NativeSelect id={id} value={value} onChange={(event) => onChange(event.target.value)}>
        {owners.map((owner) => (
          <NativeSelectOption key={owner.id} value={owner.id}>
            {owner.name}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </div>
  );
}

/** Switches the page to another account the viewer manages, through `?owner=`, for pages whose data depends on it. */
export function OwnerSwitcher({ owners, current, path }: { owners: OwnerChoice[]; current: string; path: string }) {
  const router = useRouter();
  return (
    <OwnerSelect
      owners={owners}
      value={current}
      onChange={(owner) => router.push(`${path}${path.includes("?") ? "&" : "?"}owner=${encodeURIComponent(owner)}`)}
    />
  );
}
