import type { valueErrorsEn } from "./values.en";

/** Russian texts of the messages about the values of a game's settings. */
export const valueErrorsRu: typeof valueErrorsEn = {
  valueRequired: "Без этого сервер не запустится, заполните поле",
  valueWhole: "Нужно целое число",
  valueNumber: "Нужно число",
  valueBoolean: "Нужно true или false",
  valueOneOf: "Выберите одно из: {options}",
  valueForbidden: "Такое значение нельзя",
  valueLetters: "Можно только буквы",
  valueLettersDigits: "Можно только буквы и цифры",
  valueDashes: "Можно только буквы, цифры, дефис и подчёркивание",
  valueUrl: "Нужна ссылка",
  valueFormat: "Неверный формат",
  valueMinLength: "Нужно символов: не меньше {min}",
  valueMaxLength: "Слишком длинно, можно символов: {max}",
  valueLength: "Нужно символов: ровно {size}",
  valueBetweenLength: "Нужно символов: от {min} до {max}",
  valueMin: "Не меньше {min}",
  valueMax: "Не больше {max}",
  valueSize: "Нужно ровно {size}",
  valueBetween: "От {min} до {max}",
};
