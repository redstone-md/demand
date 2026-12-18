import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

/** A message Rust sent back through the URL, such as a failed OAuth sign-in, in the page's language when known. */
export function ServerError({ message, className }: { message?: string; className?: string }) {
  const text = useServerText();
  if (!message) return null;
  return <p role="alert" className={cn("rounded-md border border-destructive/40 p-3 text-sm text-danger", className)}>{text(message)}</p>;
}
