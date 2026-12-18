import { ArrowDown } from "lucide-react";
import { useEffect, useId, useRef, useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";

/** Pixels from the bottom within which new lines keep the view pinned to the end. */
const PINNED = 24;

interface ConsolePanelProps {
  label: string;
  lines: string[];
  /** Shown instead of the lines when there are none. */
  empty: string;
  /** Text of the command field; `null` hides the field and shows `hint` instead. */
  prompt: { label: string; placeholder: string; send: string } | null;
  hint: string;
  error?: string;
  pending: boolean;
  followLabel: string;
  onSubmit: (command: string) => Promise<boolean>;
}

/** A terminal-style console: the lines a server printed, following the end unless the reader scrolled up,
 * and a one-line command field. Structure after 21st.dev's Console Panel. */
export function ConsolePanel(props: ConsolePanelProps) {
  const { label, lines, empty, prompt, hint, error, pending, followLabel, onSubmit } = props;
  const scroller = useRef<HTMLDivElement>(null);
  const [pinned, setPinned] = useState(true);
  const [command, setCommand] = useState("");
  const errorId = useId();

  useEffect(() => {
    const view = scroller.current;
    if (view && pinned) view.scrollTop = view.scrollHeight;
  }, [lines, pinned]);

  const follow = () => {
    const view = scroller.current;
    if (view) view.scrollTop = view.scrollHeight;
    setPinned(true);
  };

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!command.trim() || pending) return;
    const sent = command;
    // Typing goes on while a command is sent; only the sent text is cleared.
    if (await onSubmit(sent)) setCommand((current) => (current === sent ? "" : current));
    follow();
  };

  return (
    <section aria-label={label} className="relative overflow-hidden rounded-2xl border bg-card font-mono text-xs">
      <div
        ref={scroller}
        role="log"
        aria-live="off"
        tabIndex={0}
        onScroll={(event) => {
          const view = event.currentTarget;
          setPinned(view.scrollHeight - view.scrollTop - view.clientHeight < PINNED);
        }}
        className="h-[60vh] min-h-72 overflow-y-auto p-4 leading-5 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none focus-visible:ring-inset"
      >
        {lines.length === 0 ? (
          <p className="font-sans text-sm text-muted-foreground">{empty}</p>
        ) : (
          lines.map((line, index) => (
            // Lines have no identity of their own; the list only grows at the end or is replaced whole.
            <div key={index} className="break-all whitespace-pre-wrap text-foreground/90">
              {line || " "}
            </div>
          ))
        )}
      </div>
      {!pinned && (
        <Button
          type="button"
          size="sm"
          variant="secondary"
          onClick={follow}
          className="absolute right-4 bottom-16 font-sans shadow-sm"
        >
          <ArrowDown /> {followLabel}
        </Button>
      )}
      <div className="border-t px-4 py-2">
        {prompt ? (
          <form
            onSubmit={submit}
            className="-mx-2 flex items-center gap-2 rounded-md px-2 has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/50"
          >
            <span className="text-primary" aria-hidden="true">
              &gt;
            </span>
            <input
              name="command"
              value={command}
              onChange={(event) => setCommand(event.target.value)}
              aria-label={prompt.label}
              aria-invalid={error ? true : undefined}
              aria-describedby={error ? errorId : undefined}
              placeholder={prompt.placeholder}
              maxLength={1000}
              spellCheck={false}
              autoComplete="off"
              className="h-9 min-w-0 flex-1 bg-transparent text-base text-foreground md:text-xs placeholder:text-muted-foreground focus-visible:outline-none"
            />
            <Button type="submit" size="sm" disabled={pending || !command.trim()} className="font-sans">
              {prompt.send}
            </Button>
          </form>
        ) : (
          <p className="py-2 font-sans text-sm text-muted-foreground">{hint}</p>
        )}
        {error && <p id={errorId} className="pb-1 font-sans text-sm text-danger">{error}</p>}
      </div>
    </section>
  );
}
