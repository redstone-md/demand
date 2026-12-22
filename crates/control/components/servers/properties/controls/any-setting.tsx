import { useSetting } from "../editor-context";
import { OptionCards } from "./option-cards";
import { TextSetting } from "./text-setting";
import { ToggleTile } from "./toggle-tile";

/** A typed key with the control of its kind, for places that list keys of any section. */
export function AnySetting({ name }: { name: string }) {
  const { field } = useSetting(name);
  if (field.kind === "switch") return <ToggleTile name={name} />;
  if (field.kind === "select") return <OptionCards name={name} />;
  return <TextSetting name={name} />;
}
