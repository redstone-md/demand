/** Values a form sends without showing them; `undefined` ones are left out. */
export function HiddenInputs({ values }: { values: Record<string, string | undefined> }) {
  return Object.entries(values).map(([name, value]) =>
    value === undefined ? null : <input key={name} type="hidden" name={name} value={value} />,
  );
}
