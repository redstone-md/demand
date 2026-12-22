import type { entranceEn } from "./entrance.en";

/** Russian texts of a server's lasting address. */
export const entranceRu: typeof entranceEn = {
  title: "Адрес для друзей",
  text: "Этот адрес не меняется, где бы сервер ни работал. {machine} передаёт игроков дальше и запускает сервер, если кто-то заходит, пока он спит.",
  offerText: "Дайте серверу адрес, который не меняется: {machine} будет передавать игроков туда, где он работает.",
  address: "Друзья подключаются к",
  offerAddress: "Адрес будет таким",
  unknown: "Станет известен, когда {machine} появится в сети.",
  use: "Взять этот адрес",
  leave: "Больше не использовать",
  copy: "Скопировать адрес",
  copied: "Скопировано",
  byHand: "Настроить мост вручную",
  copyFailed: "Скопируйте вручную",
};
