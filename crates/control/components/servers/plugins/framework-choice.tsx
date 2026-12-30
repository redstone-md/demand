import { setFramework } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const FRAMEWORKS = ["oxide", "carbon"] as const;

/** A Rust server without plugins picks what loads them. */
export function FrameworkChoice({ serverId, current, allowed }: { serverId: string; current: string; allowed: boolean }) {
  const t = useTranslations("plugins.framework");
  const actionMessage = useActionMessage();
  const [pending, setPending] = useState<string>();
  const [error, setError] = useState<string>();
  const choose = async (framework: string) => {
    setPending(framework);
    setError(undefined);
    try {
      await setFramework({ id: serverId, framework });
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setPending(undefined);
    }
  };
  return (
    <section className="flex flex-col gap-5 rounded-2xl border bg-card p-5">
      <header className="max-w-2xl">
        <h2 className="text-lg font-semibold">{t("title")}</h2>
        <p className="text-sm text-muted-foreground">{t(current === "new-engine" ? "newEngine" : "text")}</p>
      </header>
      <div className="grid gap-3 @2xl:grid-cols-2">
        {FRAMEWORKS.map((name) => (
          <article key={name} className="flex flex-col gap-4 rounded-xl border bg-background/40 p-4">
            <div>
              <h3 className="font-medium">{t(name)}</h3>
              <p className="text-sm text-muted-foreground">{t(`${name}Text`)}</p>
            </div>
            <Button variant="outline" className="mt-auto self-start" disabled={!allowed || pending !== undefined} onClick={() => void choose(name)}>
              {pending === name && <CubeSpinner />} {t("choose", { name: t(name) })}
            </Button>
          </article>
        ))}
      </div>
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
    </section>
  );
}
