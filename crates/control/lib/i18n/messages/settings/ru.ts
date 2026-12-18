import type { settingsEn } from "./en";

/** Russian texts of the account settings page. */
export const settingsRu: typeof settingsEn = {
  title: "Настройки",
  lead: "Профиль, способы входа и устройства.",
  profile: {
    title: "Профиль",
    text: "Как вас видят другие.",
    name: "Имя",
    image: "Ссылка на аватар",
    submit: "Сохранить профиль",
  },
  password: {
    title: "Пароль",
    change: "После смены пароля другие устройства выйдут из аккаунта.",
    add: "Задайте пароль, чтобы входить и по почте.",
    current: "Текущий пароль",
    new: "Новый пароль",
    submitChange: "Сменить пароль",
    submitSet: "Задать пароль",
  },
  providers: {
    title: "Способы входа",
    text: "Сервисы, через которые можно войти.",
    none: "Ни один OAuth-провайдер не настроен. Задайте GITHUB_CLIENT_ID и другие ключи в .env.",
    linked: "привязан",
    link: "Привязать",
    unlink: "Отвязать",
  },
  devices: {
    title: "Устройства",
    text: "Отключённое устройство выйдет из аккаунта при следующем запросе.",
    signedIn: "Вход {time} UTC",
    current: "это устройство",
    revoke: "Отключить",
    revokeOthers: "Выйти на других устройствах",
  },
  delete: {
    title: "Удаление аккаунта",
    text: "Удаляет аккаунт, сессии и привязанные сервисы.",
    confirm: "Введите {email} для подтверждения",
    submit: "Удалить аккаунт",
  },
};
