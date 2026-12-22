import type { authEn } from "./en";

/** Russian texts of the sign-in, sign-up, password and email confirmation pages. */
export const authRu: typeof authEn = {
  email: "Почта",
  password: "Пароль",
  name: "Имя",
  continueWith: "Продолжить через {provider}",
  orEmail: "или по почте",
  quote: "Серверы спят, пока никто не играет, и просыпаются, когда заходит друг.",
  quoteFooter: "Demand, игровые серверы по требованию",
  signIn: {
    title: "С возвращением",
    lead: "Войдите в свой аккаунт.",
    submit: "Войти",
    forgot: "Забыли пароль?",
    noAccount: "Ещё нет аккаунта?",
    create: "Создать",
  },
  signUp: {
    title: "Создание аккаунта",
    lead: "Один аккаунт для всех серверов, которыми с вами поделились.",
    submit: "Создать аккаунт",
    inviteOnly: "Этот Demand только по приглашениям. Попросите у владельца ссылку: она откроет регистрацию для вашей почты.",
    registered: "Уже есть аккаунт?",
    signIn: "Войти",
  },
  forgot: {
    title: "Сброс пароля",
    lead: "Пришлём на почту ссылку, чтобы задать новый.",
    submit: "Отправить ссылку",
    back: "Ко входу",
  },
  reset: {
    title: "Новый пароль",
    lead: "Все устройства, где выполнен вход в аккаунт, будут отключены.",
    password: "Новый пароль",
    submit: "Сохранить и войти",
    noToken: "Эта страница открывается по ссылке из письма.",
    askAgain: "Запросить новую",
  },
  verify: {
    title: "Подтверждение почты",
    lead: "Один клик, и адрес подтверждён.",
    submit: "Подтвердить почту",
  },
};
