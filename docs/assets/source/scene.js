/** The picture's language, from `?lang=`; the page's own `lang` follows it. */
export const language = new URLSearchParams(location.search).get("lang") === "ru" ? "ru" : "en";
document.documentElement.lang = language;

export const clamp = (value, low, high) => Math.min(high, Math.max(low, value));

/** A smooth 0 to 1 that rests at both ends. */
export const ease = (value) => {
  const at = clamp(value, 0, 1);
  return at * at * (3 - 2 * at);
};
