import { useState } from "react";
import { useRouter } from "volt-rs/navigation";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** Runs an action for one row of a list: which rows are busy, the refresh after it, and what went wrong. */
export function useRowAction() {
  const router = useRouter();
  const message = useActionMessage();
  const [busy, setBusy] = useState<string[]>([]);
  const [error, setError] = useState<string>();
  const run = async (row: string, action: () => Promise<unknown>) => {
    setBusy((rows) => [...rows, row]);
    setError(undefined);
    try {
      await action();
      router.refresh();
    } catch (failure) {
      setError(message(failure));
    } finally {
      setBusy((rows) => rows.filter((other) => other !== row));
    }
  };
  const alert = error && (
    <p role="alert" className="text-sm text-danger">
      {error}
    </p>
  );
  return { busy, run, alert };
}
