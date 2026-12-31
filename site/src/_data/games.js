import { readFile, readdir } from "node:fs/promises";

const eggs = new URL("../../../crates/control/eggs/", import.meta.url);

/** Server programs and modpacks of Minecraft whose names do not name the game. */
const minecraft =
  /minecraft|bedrock|nukkit|pocketmine|endstone|levilamina|waterdog|velocity|bungee|viaproxy|limbo|purpur|quilt|neoforge|curseforge|technic|modrinth|ftb|tekkit|\bpack$|spigot|ketting|cuberite|youer|folia|paper|canvas|fabric|b-team|blightfall|mohist|spongevanilla|arclight/i;
/** Programs of a game that is listed once, and eggs that are no game. */
const extra = /reworked|openra -|custom source/i;

const words = (text) => ` ${text.toLowerCase().match(/[\p{L}\p{N}]+/gu)?.join(" ") ?? ""} `;
const names = (entry, egg) =>
  entry.names.some((name) => (name.startsWith("=") ? words(name) === words(egg) : words(egg).includes(words(name))));

/** The games of the built-in eggs, each once, by name. */
export default async function () {
  const read = async (file) => JSON.parse(await readFile(new URL(file, eggs), "utf8"));
  const files = (await readdir(eggs)).filter((file) => file.endsWith(".json") && file !== "art.json");
  const known = await read("art.json");
  const games = new Set(["Minecraft"]);
  for (const { name } of await Promise.all(files.map(read))) {
    if (!name) continue; // the lists beside the eggs
    const entry = known.find((candidate) => names(candidate, name));
    if (entry) games.add(entry.game);
    else if (!minecraft.test(name) && !extra.test(name)) games.add(name.replace(/ Server$/, "").replace("Teamspeak3", "TeamSpeak 3"));
  }
  return [...games].sort((a, b) => a.localeCompare(b, "en", { sensitivity: "base" }));
}
