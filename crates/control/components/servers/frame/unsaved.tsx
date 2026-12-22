import { createContext, useContext, useEffect } from "react";

/** Tells the frame of a server whether the open tab holds changes that are not saved. */
export const UnsavedContext = createContext<(unsaved: boolean) => void>(() => undefined);

/**
 * Marks the tab while `unsaved`; the frame then asks before the server is left. Nothing is undone when the tab goes
 * out of sight, since what was typed stays there.
 */
export function useUnsaved(unsaved: boolean) {
  const report = useContext(UnsavedContext);
  useEffect(() => report(unsaved), [report, unsaved]);
}
