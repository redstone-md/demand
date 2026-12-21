import { deleteCloudMachine, powerCloudMachine, type CloudMachineView, type CloudPower } from "@volt/api";
import { Moon, Sun, Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { useFormError } from "@/components/forms/use-form-error";
import { Button } from "@/components/ui/button";

/** Wake or put to sleep a cloud instance, and delete it with its disk. */
export function InstanceActions({ machine }: { machine: Pick<CloudMachineView, "machineId" | "name" | "state"> }) {
  const t = useTranslations("clouds.machine");
  const { handlers, alert } = useFormError();
  const power = (action: CloudPower) => (
    <Form action={powerCloudMachine} {...handlers}>
      <input type="hidden" name="id" value={machine.machineId} />
      <input type="hidden" name="action" value={action} />
      <Button type="submit" size="sm" variant={action === "start" ? "default" : "outline"}>
        {action === "start" ? <Sun /> : <Moon />} {t(action)}
      </Button>
    </Form>
  );
  return (
    <div className="flex flex-wrap items-center gap-2">
      {machine.state === "stopped" && power("start")}
      {(machine.state === "running" || machine.state === "pending") && power("stop")}
      <Form action={deleteCloudMachine} {...handlers}>
        <input type="hidden" name="id" value={machine.machineId} />
        <Button
          type="submit"
          size="sm"
          variant="outline"
          className="text-danger hover:bg-destructive/15 hover:text-foreground"
          aria-label={t("deleteLabel", { name: machine.name })}
          title={t("deleteLabel", { name: machine.name })}
        >
          <Trash2 /> {t("delete")}
        </Button>
      </Form>
      {alert}
    </div>
  );
}
