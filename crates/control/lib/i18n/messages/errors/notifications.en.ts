/** Messages of the notification actions, each equal to its Rust string. */
export const notificationErrorsEn = {
  notifyToken: "Paste the whole token @BotFather sent you, such as 123456789:AAE…",
  notifyTokenUnknown: "Telegram does not know this token. Copy it again.",
  notifyWebhook: "Paste the webhook URL Discord shows, such as https://discord.com/api/webhooks/…",
  notifyWebhookUnknown: "Discord does not know this webhook. Copy its URL again.",
  notifyNoChat: "Choose where the bot writes first.",
  notifyChatLost: "This chat is gone. Write to the bot again.",
  notifyBotBusy: "Another program uses this bot. Make a new bot for Demand in @BotFather and add it here instead.",
  notifyMax: "An account has up to {max} channels. Delete one first.",
  notifyBlocked: "The bot may not write there. Unblock it or add it to the group again, then test again.",
  notifyChatGone: "The chat is gone. Delete this channel and connect the bot again.",
  notifyBadToken: "Telegram does not accept the bot's token any more. Delete this channel and add it with the new token.",
  notifyWebhookGone: "The webhook was deleted in Discord. Delete this channel and add a new one.",
  notifyWait: "{service} asks to wait {seconds} seconds. Try again then.",
  notifySilent: "{service} does not answer. Try again in a minute.",
  notifyRejected: "{service} did not take the message (error {status}).",
  notifyOff: "Notifications are off on this instance: its master key cannot be loaded. See the server log.",
};
