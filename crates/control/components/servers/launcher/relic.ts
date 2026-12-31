/** Where players get the launcher. */
export const RELIC_DOWNLOAD = "https://github.com/redstone-md/relic/releases/latest";

const file = (name: string) => `${RELIC_DOWNLOAD}/download/${name}`;

export const SYSTEMS = ["windows", "macos", "linux"] as const;
export type System = (typeof SYSTEMS)[number];

/** The newest installers; Relic keeps these names from release to release. */
export const INSTALLERS = {
  windows: file("relic-launcher-windows-x86_64-setup.exe"),
  macos: file("relic-launcher-macos-universal.dmg"),
  deb: file("relic-launcher-linux-x86_64.deb"),
  rpm: file("relic-launcher-linux-x86_64.rpm"),
  /** Any other Linux. */
  command: `curl -fsSL ${file("install.sh")} | bash`,
};

/** The visitor's system; `null` for a phone or a tablet, where the launcher does not run. */
export function visitorSystem(): System | null {
  const { userAgent, maxTouchPoints } = navigator;
  // An iPad calls itself a Mac, but no Mac has a touch screen.
  if (/Android|iPhone|iPad|iPod/.test(userAgent) || (userAgent.includes("Macintosh") && maxTouchPoints > 1)) return null;
  if (userAgent.includes("Macintosh")) return "macos";
  return /Linux|X11/.test(userAgent) ? "linux" : "windows";
}
