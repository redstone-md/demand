/** English texts of the Ports section of a server's settings. */
export const portsEn = {
  title: "Ports",
  text: "The ports of this server, each open for TCP and UDP. Add one for a mod that needs its own, such as voice chat. Bridges carry it under the same number.",
  game: "Game",
  extra: "Set by the game",
  add: "Add a port",
  newTitle: "New port",
  dialogText: "Set the same number in the mod or plugin. A running server gets the port at its next start.",
  ready: "Ready choices",
  number: "Number",
  numberHint: "1024 to 65535, free on the machine and on the server's bridges. Open it in their firewalls too.",
  name: "What it is for",
  save: "Open the port",
  remove: "Close port {port}",
  restart: "The game gets a new port at its next start.",
  where: {
    simple: "Its number is port in voicechat-server.properties.",
    plasmo: "Set port under [host] in Plasmo Voice's config.toml. With 0 it uses the game's port, which a bridge can change.",
    file: "Set this number in the plugin's settings if it has another.",
  },
};
