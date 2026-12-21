import type { CrashView, ServerView } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { formatDuration, formatMoment } from "@/components/machines/format";
import { formatMemory } from "@/components/servers/memory";

/** Words for a crash: what happened, what to do about it, and when it was. */
export function useCrashText(server: ServerView) {
  const t = useTranslations("servers.crash");
  const locale = useLocale();
  const uptime = (seconds: number) => (seconds < 60 ? t("seconds", { count: seconds }) : formatDuration(seconds, locale));
  return {
    headline(crash: CrashView): string {
      if (crash.cause !== "unknown" || crash.stage === "run") return t(`cause.${crash.cause}`);
      return t(crash.stage === "install" ? "cause.unknownInstall" : "cause.unknownStart");
    },
    advice(crash: CrashView): string {
      switch (crash.cause) {
        case "outOfMemory":
          return t("advice.outOfMemory", { memory: formatMemory(server.memoryMb) });
        case "portInUse":
          return t("advice.portInUse", { port: String(server.port) });
        case "javaVersion":
          return crash.java ? t("advice.javaVersionNumber", { java: String(crash.java) }) : t("advice.javaVersion");
        default:
          return t(`advice.${crash.cause}`);
      }
    },
    facts(crash: CrashView): string {
      return [
        formatMoment(crash.at / 1000, locale),
        crash.stage !== "run" && t(crash.stage),
        crash.uptimeSeconds > 0 && t("uptime", { time: uptime(crash.uptimeSeconds) }),
        crash.exitCode != null && t("exit", { code: String(crash.exitCode) }),
      ]
        .filter(Boolean)
        .join(" · ");
    },
  };
}
