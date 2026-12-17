import type { EggForm, VariableField } from "@volt/api";

// Variables that tell players what they join: the game version first, then the port.
const KEY_VARIABLES = [/VERSION|BUILD/i, /PORT/i];

/** Up to two variables worth showing next to the server's name, such as its version. */
export function highlights(variables: VariableField[]): VariableField[] {
  return KEY_VARIABLES.flatMap((pattern) => variables.find((v) => pattern.test(v.field) && v.value) ?? []).slice(0, 2);
}

/** The egg's label for an image reference, such as "Java 21", or the reference itself. */
export function imageLabel(egg: EggForm | null | undefined, reference: string): string {
  return egg?.images.find((image) => image.reference === reference)?.label ?? reference;
}
