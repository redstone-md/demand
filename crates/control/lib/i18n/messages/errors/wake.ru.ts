import type { wakeErrorsEn } from "./wake.en";

/** Russian texts of the messages about who may start a server by joining it. */
export const wakeErrorsRu: typeof wakeErrorsEn = {
  wakersChoose: "Выберите, кто запускает сервер",
  wakersNone: "Этот сервер не запускается от входа игроков.",
  wakersUnread: "Вайтлист сейчас не прочитать: запустите сервер один раз и выберите его снова",
  wakersEmpty: "Добавьте хотя бы одного игрока",
  wakersMost: "Не больше {max} игроков",
  wakersSteam: "Нужен SteamID64: 17 цифр, первые 7656119",
  joinCloudOn: "Теперь вход игрока может создать машину.",
  joinCloudOff: "Вход игрока больше не создаёт машину.",
};
