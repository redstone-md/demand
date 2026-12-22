/** Messages about modpacks Rust sends, by the rules of `errors/en.ts`. */
export const packErrorsEn = {
  packUnreadable: "The pack's archive cannot be read right now; try again in a minute.",
  packForeignArchive: "The pack's archive is on a site packs may not load files from.",
  packForeignFile: "{file} comes from a site packs may not load files from.",
  packNewFormat: "The pack uses a newer format than this version of Demand reads.",
  packTooManyFiles: "The pack lists too many files.",
  packNoLoader: "The pack has no mod loader Demand can install.",
  packLoader: "Demand cannot install the mod loader {name}.",
  packNoFile: "This version has no file Demand can install.",
  packAppOnly: "The author of this pack lets only CurseForge's own app download it.",
  packNoManifest: "This version has no manifest, so Demand cannot tell what it needs.",
  packBlocked: "Only CurseForge's own app may download these mods: {mods}.",
  packOldAgent: "The agent on this server's machine is too old to install modpacks; update it.",
  packSaved: "The next start installs the new version.",
  packSnapshot: "The snapshot is still being taken. The new version is saved once it is done.",
};
