import type { SetupStep } from "@volt/api";
import { Check } from "lucide-react";
import { useTranslations } from "use-intl";

import { cn } from "@/lib/utils";

/** The pages after the account, in order. */
export const STEPS: SetupStep[] = ["machine", "backups", "extras", "server", "done"];

type RailStep = SetupStep | "account";
const RAIL: RailStep[] = ["account", ...STEPS];

/** How far the setup is. Steps already seen can be opened again; the account cannot, it is made. */
export function Rail({ step, reached, onStep }: { step: RailStep; reached: number; onStep?: (step: SetupStep) => void }) {
  const t = useTranslations("setup");
  const at = RAIL.indexOf(step);
  return (
    <nav aria-label={t("title")} className="min-w-0">
      <p className="text-center text-sm text-muted-foreground tabular-nums @4xl/setup:sr-only">{`${at + 1} / ${RAIL.length}`}</p>
      <ol className="hidden items-center gap-1 @4xl/setup:flex">
        {RAIL.map((key, index) => {
          const seen = index < at || index - 1 <= reached;
          const open = key !== "account" && seen && index !== at && onStep !== undefined;
          const content = (
            <>
              <span
                className={cn(
                  "grid size-6 place-items-center rounded-full border text-xs font-semibold tabular-nums transition-colors",
                  index < at && "border-primary bg-primary/25 text-link",
                  index === at && "border-primary bg-primary text-primary-foreground",
                )}
              >
                {index < at ? <Check className="size-3.5" aria-hidden="true" /> : index + 1}
              </span>
              <span className={cn("text-sm", index === at ? "font-medium" : "max-@6xl/setup:sr-only")}>{t(`steps.${key}`)}</span>
            </>
          );
          return (
            <li key={key} className="flex items-center gap-1">
              {index > 0 && <span aria-hidden="true" className={cn("h-px w-4 bg-border transition-colors", index <= at && "bg-primary")} />}
              {open ? (
                <button
                  type="button"
                  onClick={() => onStep(key)}
                  className="flex items-center gap-2 rounded-full p-1.5 pr-2 text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
                >
                  {content}
                </button>
              ) : (
                <span aria-current={index === at ? "step" : undefined} className={cn("flex items-center gap-2 p-1.5 pr-2 text-muted-foreground", index === at && "text-foreground")}>
                  {content}
                </span>
              )}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
