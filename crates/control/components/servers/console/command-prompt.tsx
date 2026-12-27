import { SendHorizontal } from "lucide-react";
import { useEffect, useId, useMemo, useState, type KeyboardEvent } from "react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

import { CommandHistory } from "./command-history";
import { SuggestionList } from "./suggestion-list";
import { suggest, type Suggestion } from "./suggestions";

interface CommandPromptProps {
  serverId: string;
  /** Why commands cannot be sent now; `null` while they can. */
  disabledReason: string | null;
  players: readonly string[];
  /** The text in the field, owned by the console so player actions can fill it. */
  value: string;
  onValue: (value: string) => void;
  pending: boolean;
  error?: string;
  /** Resolves `true` once the command was sent. */
  onSend: (command: string) => Promise<boolean>;
}

/** The one-line command field with history (kept per server) and suggestions that open above it. */
export function CommandPrompt(props: CommandPromptProps) {
  const { serverId, disabledReason, players, value, onValue, pending, error, onSend } = props;
  const t = useTranslations("servers.console");
  const [history, setHistory] = useState(() => CommandHistory.empty(serverId));
  // What the reader typed; arrows preview suggestions in the field without changing the list.
  const [typed, setTyped] = useState(value);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const listId = useId();
  const errorId = useId();
  const reasonId = useId();

  useEffect(() => setHistory(CommandHistory.load(serverId)), [serverId]);
  // A value set from outside, such as a player action, becomes what was typed.
  useEffect(() => {
    if (value !== typed && (active < 0 || !open)) setTyped(value);
  }, [value]);

  const items = useMemo(() => suggest(typed, history.entries, players), [typed, history, players]);
  const shown = open && items.length > 0;

  const close = () => {
    setOpen(false);
    setActive(-1);
  };
  const type = (text: string) => {
    setTyped(text);
    onValue(text);
    setActive(-1);
    setOpen(text !== "" && suggest(text, history.entries, players).length > 0);
  };
  const accept = (item: Suggestion) => {
    setTyped(item.value);
    onValue(item.value);
    close();
  };
  const move = (step: 1 | -1) => {
    if (items.length === 0) return;
    const next = active < 0 ? (step === 1 ? 0 : items.length - 1) : (active + step + items.length) % items.length;
    setOpen(true);
    setActive(next);
    onValue(items[next].value);
  };

  const send = async () => {
    // Vanilla takes commands with or without the slash; the console always sends them without.
    const command = value.trim().replace(/^\//, "").trim();
    if (!command || pending || disabledReason) return;
    close();
    if (await onSend(command)) {
      setHistory((current) => current.add(command));
      setTyped("");
      onValue("");
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      // The list opens upwards with the first item nearest the field, so ArrowUp walks back in history.
      move(event.key === "ArrowUp" ? 1 : -1);
    } else if ((event.key === "Enter" && shown && active >= 0) || (event.key === "Tab" && shown)) {
      // Enter takes a suggestion only once one is highlighted; otherwise it sends what was typed.
      event.preventDefault();
      accept(items[Math.max(active, 0)]);
    } else if (event.key === "Tab" && typed !== "" && items.length > 0) {
      event.preventDefault();
      setOpen(true);
    } else if (event.key === "Enter") {
      event.preventDefault();
      void send();
    } else if (event.key === "Escape" && shown) {
      event.preventDefault();
      onValue(typed);
      close();
    } else if (event.key === "Backspace" && value === "") {
      close();
    }
  };

  const field = (
    <div className="flex min-w-0 flex-1 items-center gap-2 rounded-md px-2 has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/50">
      <span className="text-console-link" aria-hidden="true">
        ›
      </span>
      <input
        name="command"
        role="combobox"
        aria-expanded={shown}
        aria-controls={listId}
        aria-autocomplete="list"
        aria-activedescendant={shown && active >= 0 ? `${listId}-${active}` : undefined}
        aria-label={t("command")}
        aria-invalid={error ? true : undefined}
        aria-describedby={[error ? errorId : null, disabledReason ? reasonId : null].filter(Boolean).join(" ") || undefined}
        value={value}
        disabled={disabledReason !== null}
        placeholder={disabledReason ?? t("placeholder")}
        maxLength={1000}
        spellCheck={false}
        autoComplete="off"
        onChange={(event) => type(event.target.value)}
        onKeyDown={onKeyDown}
        onFocus={() => setOpen(typed !== "" && items.length > 0)}
        onBlur={close}
        className="h-10 min-w-0 flex-1 bg-transparent font-mono text-base text-console-foreground placeholder:text-console-foreground/65 focus-visible:outline-none disabled:cursor-not-allowed md:text-[12.5px]"
      />
    </div>
  );

  return (
    <div className="relative border-t border-console-foreground/10 px-2 py-1.5">
      {shown && <SuggestionList id={listId} items={items} active={active} onPick={accept} />}
      <div className="flex items-center gap-1">
        {disabledReason ? (
          <>
            <Tooltip>
              <TooltipTrigger asChild>
                <div className="flex min-w-0 flex-1">{field}</div>
              </TooltipTrigger>
              <TooltipContent>{disabledReason}</TooltipContent>
            </Tooltip>
            <span id={reasonId} className="sr-only">
              {disabledReason}
            </span>
          </>
        ) : (
          field
        )}
        <Button
          type="button"
          size="icon"
          onClick={() => void send()}
          disabled={pending || disabledReason !== null || !value.trim()}
          aria-label={t("send")}
        >
          <SendHorizontal aria-hidden="true" />
        </Button>
      </div>
      {error && (
        <p id={errorId} role="alert" className="px-2 pb-1 font-sans text-sm text-danger">
          {error}
        </p>
      )}
    </div>
  );
}
