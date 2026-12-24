import type { checkErrorsEn } from "./checks.en";

/** Russian texts of the messages about checks of backups. */
export const checkErrorsRu: typeof checkErrorsEn = {
  checkGaveWay: "Проверка уступила серверу и пройдёт в другой раз.",
  checkNoRoom: "На диске машины мало места для пробной копии: нужно {needed} ГиБ, свободно {free} ГиБ.",
  checkOutdated: "Агент на этой машине слишком старый и не умеет проверять бэкапы, обновите его.",
  checkOther: "На этой машине уже проверяется другой бэкап, попробуйте, когда проверка закончится.",
  checkBroken: "Бэкап не восстанавливается: {detail}",
};
