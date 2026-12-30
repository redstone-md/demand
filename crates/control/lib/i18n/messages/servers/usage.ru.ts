import type { usageEn } from "./usage.en";

/** Russian texts of what a running server uses. */
export const usageRu: typeof usageEn = {
  label: "Нагрузка",
  cpu: "Процессор",
  memory: "Память",
  disk: "Диск",
  io: "Ввод-вывод",
  ioShort: "I/O",
  network: "Сеть",
  of: "/ {total}",
  free: "Свободно {free}",
  measuring: "Считаем размер файлов",
  read: "Чтение",
  written: "Запись",
  received: "Принято",
  sent: "Отдано",
  uncounted: "Эта машина такое не считает.",
  outdated: "Агент на {machine} слишком старый и не показывает нагрузку. <link>Обновите его</link>, и здесь появятся процессор, память, диск и сеть.",
};
