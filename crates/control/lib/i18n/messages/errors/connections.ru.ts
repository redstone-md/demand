import type { connectionErrorsEn } from "./connections.en";

/** Russian texts of the connected apps' messages. */
export const connectionErrorsRu: typeof connectionErrorsEn = {
  appUnknown: "Это приложение здесь больше не зарегистрировано. Удалите подключение в приложении и добавьте его снова.",
  appAddress: "Приложение указало адрес, который не регистрировало.",
  appRequest: "Приложение прислало запрос, который панель не понимает.",
  appTarget: "Приложение просит доступ к другому серверу.",
  appViewOnly: "Приложение просило только просмотр.",
  appLimit: "Сначала отключите одно из приложений: у аккаунта их может быть не больше 50.",
};
