import type { Notice } from "@volt/api";
import { useEffect } from "react";

function Added({ onDone }: { onDone: () => void }) {
  // onDone may return a promise, which an effect must not.
  useEffect(() => void onDone(), []);
  return null;
}

/** For the `result` of a form: calls `onDone` once the action has answered. */
export const added = (onDone: () => void) => (_: Notice) => <Added onDone={onDone} />;
