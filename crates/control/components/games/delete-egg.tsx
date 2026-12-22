import { deleteEgg, type EggSummary } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { Button } from "@/components/ui/button";

/** Removes an egg from the catalogue; built-in ones have no such button. */
export function DeleteEgg({ egg }: { egg: EggSummary }) {
  const t = useTranslations("games");
  if (egg.origin === "builtin") return null;
  return (
    <Form action={deleteEgg} className="relative z-10">
      <input type="hidden" name="id" value={egg.id} />
      <Button
        type="submit"
        size="icon"
        className="size-8 bg-black/60 text-white backdrop-blur hover:bg-destructive"
        aria-label={t("remove", { name: egg.name })}
        title={t("remove", { name: egg.name })}
      >
        <Trash2 />
      </Button>
    </Form>
  );
}
