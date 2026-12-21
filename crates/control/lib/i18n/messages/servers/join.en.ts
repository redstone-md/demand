/** English texts of the "Start when a player joins" switch. */
export const joinEn = {
  label: "Start when a player joins",
  /** Under the box of a new server. */
  newHint: "Works on your own machines while they are online: Demand answers players on the port above and starts the server, and the game itself runs on a port behind it.",
  offHint: "Demand will answer players on port {port} of this machine and start the server. Open that port in your firewall and router.",
  /** The game itself holds Minecraft's usual port. */
  defaultHint: "To let players use {wanted}, first save another port for the game above.",
  onHint: "Players connect to port {port}. While the server sleeps they see that it does, and joining starts it.",
  bridgedHint: "The bridge on another machine starts it; see Bridge below.",
  offlineHint: "The machine is offline: start its agent to turn this on.",
  needsHint: "This server has no machine that stays on. Choose an always-on machine under Bridge below, and it will start the server.",
  gamePortHint: "The game's own port. Players connect to {port}, where Demand waits for them.",
  on: "A player's join starts the server.",
  off: "Nothing starts the server when a player joins: only you can, from the panel.",
  asleep: "The server goes to sleep, but a player's join does not wake it: only you can, from the panel.",
  turnOn: "Start on join",
  openSettings: "Set up a bridge",
  woken: "A player joined and started the server.",
};
