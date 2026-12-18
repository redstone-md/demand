import type { adminEn } from "./en";

/** Russian texts of the admin area. */
export const adminRu: typeof adminEn = {
  title: "Админка",
  lead: "Сервисы, на которых работает этот Demand, и кто может создать аккаунт.",
  users: "Пользователи",
  database: "База данных",
  cache: "Кеш и сессии",
  mail: "Почта",
  mailLog: "пишется в лог",
  registration: {
    title: "Регистрация",
    text: "По приглашениям: новые аккаунты появляются по ссылкам-приглашениям, плюс первый аккаунт пустого инстанса. Открытая: зарегистрироваться может любой.",
    label: "Кто может создать аккаунт",
    inviteOnly: "По приглашениям",
    open: "Открытая",
    submit: "Сохранить",
  },
  list: {
    title: "Пользователи",
    count: "{count, plural, one {# аккаунт} few {# аккаунта} other {# аккаунтов}}",
    search: "Поиск по имени или почте",
    searchButton: "Найти",
    user: "Пользователь",
    role: "Роль",
    joined: "Создан",
    actions: "Действия",
    unconfirmed: "не подтверждена",
    roles: { admin: "админ", member: "участник" },
    makeMember: "Сделать участником",
    makeAdmin: "Сделать админом",
    delete: "Удалить",
  },
};
