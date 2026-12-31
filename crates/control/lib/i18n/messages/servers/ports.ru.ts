import type { portsEn } from "./ports.en";

/** Russian texts of the Ports section of a server's settings. */
export const portsRu: typeof portsEn = {
  title: "Порты",
  text: "Порты этого сервера, каждый открыт для TCP и UDP. Добавьте свой для мода, которому он нужен, например для голосового чата. Мосты пробрасывают его под тем же номером.",
  game: "Игра",
  extra: "Задан игрой",
  add: "Добавить порт",
  newTitle: "Новый порт",
  dialogText: "Укажите тот же номер в моде или плагине. Работающий сервер получит порт при следующем запуске.",
  ready: "Готовые варианты",
  number: "Номер",
  numberHint: "От 1024 до 65535, свободный на машине и на мостах сервера. Откройте его и в их файрволах.",
  name: "Для чего",
  save: "Открыть порт",
  remove: "Закрыть порт {port}",
  restart: "Игра получит новый порт при следующем запуске.",
  where: {
    simple: "Номер задаёт port в voicechat-server.properties.",
    plasmo: "Укажите port в разделе [host] файла config.toml у Plasmo Voice. При 0 он берёт порт игры, а мост может его менять.",
    file: "Укажите этот номер в настройках плагина, если там другой.",
  },
};
