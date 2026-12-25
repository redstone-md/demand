import type { voiceErrorsEn } from "./voice.en";

/** Messages of the voice module, by the rules of `errors/en.ts`. */
export const voiceErrorsRu: typeof voiceErrorsEn = {
  voiceOffline: "Сначала запустите сервер: каналы доступны, только пока он работает.",
  voiceOutdated: "Агент на этой машине слишком старый, чтобы управлять TeamSpeak. Обновите его.",
  voiceNoQuery: "Demand не может войти на этот сервер TeamSpeak. Проверьте порт и пароль запросов в настройках игры.",
  voiceGone: "На сервере этого уже нет. Страница показывает, что там сейчас.",
  voiceNameTaken: "Канал с таким названием уже есть",
  voiceName: "Введите название",
  voiceLimit: "От 1 до 1024 человек",
  voiceMessage: "Введите сообщение",
  voiceBanner: "Нужен адрес картинки, начиная с https://",
  voiceNoKey: "TeamSpeak не создал ключ. Попробуйте ещё раз.",
  voiceIcon: "Выберите одну из предложенных иконок",
  voiceSays: "Ответ TeamSpeak: {reason}",
};
