import type { artEn } from "./art.en";

/** Russian texts of the choice of a server's banner and icon. */
export const artRu: typeof artEn = {
  change: "Сменить оформление",
  title: "Оформление",
  lead: "Видно на странице и карточке сервера всем, у кого есть к нему доступ.",
  banner: "Баннер",
  icon: "Иконка",
  default: "Как у игры",
  own: "Своя картинка",
  bannerHint: "PNG, JPEG или WebP до {limit}. Лучше широкая, например 1920 × 640.",
  iconHint: "PNG, JPEG или WebP до {limit}. Лучше квадратная.",
  tooLarge: "Картинка больше {limit}. Уменьшите её и попробуйте снова.",
  presets: {
    ocean: "Океан",
    forest: "Лес",
    snow: "Снега",
    desert: "Пустыня",
    mesa: "Каньон",
    cherry: "Вишнёвая роща",
    dusk: "Закат",
    swamp: "Ночное болото",
    nether: "Подземелье",
    end: "Острова в пустоте",
  },
};
