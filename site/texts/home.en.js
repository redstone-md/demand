export const shown = ["Minecraft", "Rust", "Valheim", "Palworld", "Satisfactory", "Terraria", "Project Zomboid", "Factorio", "ARK: Survival Ascended", "7 Days to Die", "Counter-Strike 2", "Enshrouded", "V Rising", "DayZ", "Team Fortress 2", "Euro Truck Simulator 2", "Core Keeper", "Don't Starve Together", "Space Engineers", "Left 4 Dead 2", "Vintage Story", "TeamSpeak"];

export default {
  title: "Game servers that sleep until a friend joins",
  lead: "Demand is a free, open-source panel. It runs your servers on your own machines or in your own cloud, starts them when somebody joins and backs them up when everybody has left.",
  star: "See it on GitHub",
  how: "How much does it save?",
  isles: {
    asleep: "asleep",
    waking: "waking up",
    playing: "% playing",
    join: "Join %",
    hint: "Every island is a server. Join one.",
    list: [
      { art: "mine", name: "Satisfactory", players: 2 },
      { art: "deep", name: "Terraria", players: 3 },
      { art: "forest", name: "Valheim", players: 4 },
      { art: "snow", name: "Minecraft", players: 6 },
      { art: "desert", name: "Rust", players: 5 },
    ],
  },
  hours: {
    title: "An empty server costs as much as a full one",
    ask: "Hours a week you really play",
    always: "Always on",
    demand: "With Demand",
    unit: "h",
    share: "of the week the machine is free for something else, or not on your cloud bill at all.",
    steps: [
      { title: "A friend joins", text: "They use the address they always use. Joining is what starts the server." },
      { title: "Demand finds a machine", text: "First one of yours, for free. If none has room, it creates one in your cloud account and brings the world back." },
      { title: "Everybody leaves", text: "After ten quiet minutes the server saves, stops and puts an encrypted backup into your storage." },
    ],
  },
  panel: {
    title: "One panel for all of it",
    text: "Console, players, files, mods, backups and live load, on a computer or a phone.",
    alt: "The Demand panel with a list of game servers, and a server's console on a phone",
  },
  games: {
    title: "More than 200 games",
    text: "Minecraft with every common loader, and most of what people host for friends. Any other Pterodactyl or Pelican egg can be imported.",
    shown,
    all: "The whole list",
  },
  address: {
    title: "One address, whatever runs behind it",
    lines: [
      "Your PC, NAS and VPS work as one pool. A server runs where there is room and takes its world along.",
      "A small machine that is always on can be a bridge: it gives a home server a public address without port forwarding, and wakes it.",
      "With several bridges, one name leads each player to the bridge of their country.",
    ],
    alt: "Players from three countries use one address; bridges take them to the machine the world is on",
  },
  extras: {
    title: "And the work around it",
    list: [
      { title: "Mods and modpacks", text: "Packs from Modrinth, CurseForge, FTB and Technic, plugins with their dependencies. A mod that crashes the server at start is switched off, if nothing else needs it." },
      { title: "Backups that were tried", text: "Encrypted, to S3, Google Drive, Dropbox, OneDrive, Yandex Disk or a disk. About once a week Demand restores one on trial." },
      { title: "Friends with limits", text: "Invite by link: from only pressing Start to running the place with you." },
      { title: "Who may wake it", text: "In Minecraft, Rust and Valheim: anyone, or only the players you name. Then scanners do not start your server." },
      { title: "A launcher for players", text: "In Relic they press Play. The game, mods and Java are installed for them." },
      { title: "AI agents", text: "Nearly every action is in the API and MCP, so an assistant can run your servers." },
    ],
  },
  faq: {
    title: "Questions",
    list: [
      { question: "Is Demand free?", answer: "Yes. It is open source under AGPL-3.0, and you run it yourself. You pay only for machines and storage you rent from others, if you rent any." },
      { question: "What do I need to start?", answer: "One Linux machine that stays on, x86-64 or ARM: a small VPS, a home server or a NAS. Docker is installed for you if it is missing. The panel itself needs less than 1 GB of memory; games need their own." },
      { question: "How long does a sleeping server take to start?", answer: "On your own machine only the game itself has to load. A cloud machine has to be created and the backup restored first, which takes minutes; keeping its disk makes that shorter." },
      { question: "Can the panel sleep too?", answer: "No. The panel and a bridge stay on, because something has to notice that a player joined. Both fit on a very small machine." },
      { question: "Which clouds can it use?", answer: "AWS and Google Cloud, with your own account and credits. A machine from any other host works as your own machine: you add it with one command." },
      { question: "Is there a hosted version?", answer: "Not yet. It is on the roadmap." },
    ],
  },
};
