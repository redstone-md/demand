import type { notificationErrorsEn } from "./notifications.en";

/** Russian texts of the notification actions. */
export const notificationErrorsRu: typeof notificationErrorsEn = {
  notifyToken: "Вставьте токен от @BotFather целиком, например 123456789:AAE…",
  notifyTokenUnknown: "Telegram не знает этот токен. Скопируйте его ещё раз.",
  notifyWebhook: "Вставьте URL вебхука из Discord, например https://discord.com/api/webhooks/…",
  notifyWebhookUnknown: "Discord не знает этот вебхук. Скопируйте URL ещё раз.",
  notifyNoChat: "Сначала выберите, куда писать боту.",
  notifyChatLost: "Этого чата больше нет. Напишите боту ещё раз.",
  notifyBotBusy: "Этим ботом пользуется другая программа. Создайте для Demand нового бота в @BotFather и добавьте его.",
  notifyMax: "В аккаунте может быть до {max} каналов. Сначала удалите один.",
  notifyBlocked: "Бот не может писать в этот чат. Разблокируйте его или снова добавьте в группу и повторите проверку.",
  notifyChatGone: "Этого чата больше нет. Удалите канал и подключите бота заново.",
  notifyBadToken: "Telegram больше не принимает токен бота. Удалите канал и добавьте его с новым токеном.",
  notifyWebhookGone: "Вебхук удалили в Discord. Удалите канал и добавьте новый.",
  notifyWait: "{service} просит подождать {seconds} с. Попробуйте позже.",
  notifySilent: "{service} не отвечает. Попробуйте через минуту.",
  notifyRejected: "{service} не принял сообщение (ошибка {status}).",
  notifyOff: "Уведомления выключены: не удалось загрузить мастер-ключ этого Demand. Подробности в логе сервера.",
};
