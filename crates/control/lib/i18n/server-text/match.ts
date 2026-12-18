/** A catalogue key and the values to fill into its text. */
export interface Match {
  key: string;
  values: Record<string, string>;
}

const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Turns `We sent a new link to {email}.` into a pattern that captures `email`; case is ignored. */
function pattern(template: string): RegExp {
  const parts = template.split(/(\{\w+\})/);
  const source = parts.map((part) => (/^\{\w+\}$/.test(part) ? `(?<${part.slice(1, -1)}>.+?)` : escape(part))).join("");
  return new RegExp(`^${source}$`, "i");
}

/**
 * Finds which of the English `templates` a message from Rust is, with the values Rust filled in, or `null` for a
 * message the catalogue does not know.
 */
export function matchMessage(message: string, templates: Record<string, string>): Match | null {
  for (const [key, template] of Object.entries(templates)) {
    const found = pattern(template).exec(message.trim());
    if (found) return { key, values: { ...found.groups } };
  }
  return null;
}
