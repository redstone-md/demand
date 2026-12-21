import type { EggForm, VariableField } from "@volt/api";

/** The value of the variable that sets the game's version, such as `latest`; nothing when the game has none. */
export function gameVersion(variables: VariableField[]): string | undefined {
  return variables.find((variable) => /VERSION|BUILD/i.test(variable.field) && variable.value)?.value;
}

/** The egg's label for an image reference, such as "Java 21", or the reference itself. */
export function imageLabel(egg: EggForm | null | undefined, reference: string): string {
  return egg?.images.find((image) => image.reference === reference)?.label ?? reference;
}
