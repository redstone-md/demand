import type { packErrorsEn } from "./packs.en";

export const packErrorsRu: typeof packErrorsEn = {
  packUnreadable: "Архив сборки сейчас не читается, попробуйте через минуту.",
  packForeignArchive: "Архив сборки лежит на сайте, с которого сборкам нельзя брать файлы.",
  packForeignFile: "{file} берётся с сайта, с которого сборкам нельзя брать файлы.",
  packNewFormat: "Формат сборки новее, чем понимает эта версия Demand.",
  packTooManyFiles: "В сборке слишком много файлов.",
  packNoLoader: "В сборке нет загрузчика модов, который Demand умеет ставить.",
  packLoader: "Demand не умеет ставить загрузчик модов {name}.",
  packNoFile: "У этой версии нет файла, который Demand может установить.",
  packAppOnly: "Автор этой сборки разрешает скачивать её только приложению CurseForge.",
  packNoManifest: "У этой версии нет манифеста, поэтому Demand не знает, что ей нужно.",
  packBlocked: "Эти моды может скачивать только приложение CurseForge: {mods}.",
  packOldAgent: "Агент на машине этого сервера слишком старый и не умеет ставить сборки, обновите его.",
  packSaved: "Новая версия установится при следующем запуске.",
  packSnapshot: "Снимок ещё делается. Новая версия сохранится, когда он будет готов.",
};
