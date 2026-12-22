import { addMachine, type JoinCommand, type MachineView } from "@volt/api";
import { useRef, useState, type FormEvent, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { CommandBlock } from "@/components/machines/command-block";
import { formatBytes } from "@/components/machines/format";
import { OsIcon } from "@/components/machines/os-icon";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

import { Footer } from "../footer";
import { Frame, type SceneLook } from "../frame";
import { Ready } from "../option";

interface AddComputerProps {
  machines: MachineView[];
  header: ReactNode;
  scene: SceneLook;
  stage: ReactNode;
  onBack: () => void;
  onDone: () => void;
}

/** One command for the other computer, and a wait that ends by itself when it connects. */
export function AddComputer({ machines, header, scene, stage, onBack, onDone }: AddComputerProps) {
  const t = useTranslations("setup.computer");
  const message = useActionMessage();
  const [name, setName] = useState(t("defaultName"));
  const [join, setJoin] = useState<JoinCommand | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const before = useRef(new Set(machines.map((machine) => machine.id)));
  const arrived = join && machines.find((machine) => machine.online && !before.current.has(machine.id));

  const ask = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError(undefined);
    try {
      setJoin(await addMachine({ owner: null, name }));
    } catch (failure) {
      setError(message(failure, "name"));
    } finally {
      setBusy(false);
    }
  };
  return (
    <Frame id="computer" title={t("title")} text={t("text")} header={header} scene={scene} stage={stage} footer={<Footer onBack={onBack} onNext={arrived ? onDone : undefined} />}>
      {!join ? (
        <form data-part="" onSubmit={ask} className="grid gap-4">
          <div className="grid gap-2">
            <Label htmlFor="computer-name">{t("name")}</Label>
            <Input id="computer-name" value={name} required maxLength={60} autoComplete="off" onChange={(event) => setName(event.target.value)} />
          </div>
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <Button type="submit" size="lg" pending={busy} className="h-11">
            {t("submit")}
          </Button>
        </form>
      ) : (
        <div data-part="" className="grid gap-5">
          <div className="grid gap-2">
            <p className="text-sm">{t("run")}</p>
            <CommandBlock command={join.install} />
          </div>
          <div role="status">
            {arrived ? (
              <ul>
                <Ready
                  icon={<OsIcon distribution={arrived.facts.distribution} os={arrived.facts.os} className="size-11" />}
                  title={t("done", { name: arrived.name })}
                  text={formatBytes(arrived.facts.memoryBytes)}
                />
              </ul>
            ) : (
              <div className="flex items-center gap-4 rounded-2xl border border-dashed p-4">
                <span className="grid size-11 shrink-0 place-items-center">
                  <CubeSpinner />
                </span>
                <span>
                  <span className="block font-medium">{t("waiting", { name })}</span>
                  <span className="block text-sm text-muted-foreground">{t("waitingHint")}</span>
                </span>
              </div>
            )}
          </div>
        </div>
      )}
    </Frame>
  );
}
