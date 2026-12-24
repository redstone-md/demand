import type { launcherErrorsEn } from "./launcher.en";

/** Messages of the players' launcher, by the rules of `errors/en.ts`. */
export const launcherErrorsRu: typeof launcherErrorsEn = {
  launcherElsewhere: "В лаунчере могут быть только серверы аккаунта, который настраивал эту панель.",
  launcherNoJava: "Лаунчер работает только с серверами Minecraft Java.",
  launcherOldAgent: "Агент на машине этого сервера слишком старый для лаунчера, обновите его.",
  launcherOldAgentStart: "Агент на машине этого сервера слишком старый для лаунчера. Обновите его или выключите лаунчер.",
  launcherNoEngine: "Загрузчик и версия игры пока неизвестны. Запустите сервер один раз.",
  launcherName: "От 3 до 16 латинских букв, цифр или подчёркиваний.",
  launcherTaken: "Этот ник занят.",
  launcherCodeForName: "Код для этого ника уже есть.",
  launcherManyInvites: "Открытых приглашений слишком много. Сначала удалите лишние.",
  launcherDescription: "Не больше {max} символов.",
  launcherFtbDown: "Feed The Beast сейчас не отвечает. Повторите через минуту.",
  launcherFtbUnknown: "У Feed The Beast нет такой версии сборки.",
  launcherFtbFile: "Feed The Beast не отдаёт файл {file}.",
  launcherLoad: "Не удалось загрузить {file}: {why}",
  launcherLarge: "Файл {file} слишком большой для лаунчера.",
  launcherArchive: "Архив сборки не читается.",
};
