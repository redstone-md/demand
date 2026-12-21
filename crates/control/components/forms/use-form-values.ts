import { useEffect, useRef, useState, type RefObject } from "react";

/** Live values of fields of the form that holds `anchor`, for hints that follow what is typed. */
export function useFormValues<Name extends string>(initial: Record<Name, string>): [RefObject<HTMLDivElement | null>, Record<Name, string>] {
  const anchor = useRef<HTMLDivElement>(null);
  const [values, setValues] = useState(initial);
  const names = Object.keys(initial).join(",");
  useEffect(() => {
    const form = anchor.current?.closest("form");
    if (!form) return;
    const read = () => {
      const next = {} as Record<Name, string>;
      for (const name of names.split(",") as Name[]) {
        const field = form.elements.namedItem(name);
        const known = field instanceof HTMLInputElement || field instanceof HTMLSelectElement || field instanceof RadioNodeList;
        next[name] = known ? field.value : "";
      }
      // Keep the same object when nothing watched changed, so other fields' typing does not re-render.
      setValues((prev) => (Object.keys(next).every((name) => prev[name as Name] === next[name as Name]) ? prev : next));
    };
    read();
    form.addEventListener("input", read);
    form.addEventListener("change", read);
    return () => {
      form.removeEventListener("input", read);
      form.removeEventListener("change", read);
    };
  }, [names]);
  return [anchor, values];
}
