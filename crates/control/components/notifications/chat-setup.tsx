import { chooseTelegramChat, findTelegramChat, type ChannelView, type ChatView } from "@volt/api";
import { ExternalLink, RotateCw, UsersRound } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const EVERY_MS = 3000;
/** About five minutes; a page left open does not ask Telegram for ever. */
const MAX_TRIES = 100;

interface ChatSetupProps {
  channel: ChannelView;
  links: NonNullable<ChannelView["setup"]>;
}

/** The last step of a Telegram channel: it waits until the bot hears from its owner, then takes that chat. */
export function ChatSetup({ channel, links }: ChatSetupProps) {
  const t = useTranslations("notifications.setup");
  const router = useRouter();
  const actionMessage = useActionMessage();
  const [chats, setChats] = useState<ChatView[]>([]);
  const [searching, setSearching] = useState(true);
  const [choosing, setChoosing] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!searching) return;
    let timer: number;
    let left = MAX_TRIES;
    let over = false;
    const look = async () => {
      try {
        // A page in the background waits; its owner is in Telegram and comes back.
        if (!document.hidden) {
          left -= 1;
          const found = await findTelegramChat({ id: channel.id });
          if (over) return;
          if (found.connected) return router.refresh();
          setChats(found.chats);
        }
      } catch (failure) {
        if (over) return;
        setError(actionMessage(failure));
        return setSearching(false);
      }
      if (left > 0) timer = window.setTimeout(look, EVERY_MS);
      else setSearching(false);
    };
    void look();
    return () => {
      over = true;
      window.clearTimeout(timer);
    };
  }, [searching, channel.id]);

  const choose = async (chat: string) => {
    setChoosing(true);
    setError(undefined);
    try {
      await chooseTelegramChat({ id: channel.id, chat });
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setChoosing(false);
    }
  };

  return (
    <div className="grid gap-3 rounded-xl border border-primary/40 bg-primary/5 p-4 text-sm">
      <div className="space-y-1">
        <p className="font-medium break-words">{t("title", { bot: channel.bot })}</p>
        <p className="text-muted-foreground">{t("text")}</p>
      </div>
      <div className="flex flex-wrap gap-2">
        <Button asChild size="sm">
          <a href={links.startLink} target="_blank" rel="noreferrer">
            <ExternalLink /> {t("start")}
          </a>
        </Button>
        <Button asChild size="sm" variant="outline">
          <a href={links.groupLink} target="_blank" rel="noreferrer">
            <UsersRound /> {t("group")}
          </a>
        </Button>
      </div>
      {chats.length > 0 && (
        <div className="grid gap-2">
          <p>{t("offered")}</p>
          <div className="flex flex-wrap gap-2">
            {chats.map((chat) => (
              <Button key={chat.id} size="sm" variant="secondary" disabled={choosing} onClick={() => void choose(chat.id)} className="max-w-full">
                <span className="truncate">{chat.title || chat.id}</span>
              </Button>
            ))}
          </div>
        </div>
      )}
      <div role="status" className="flex flex-wrap items-center gap-2 text-muted-foreground">
        {searching ? (
          <>
            <CubeSpinner /> {t("waiting")}
          </>
        ) : (
          <>
            {error ? <span className="text-danger">{error}</span> : t("paused")}
            <Button
              size="sm"
              variant="ghost"
              onClick={() => {
                setError(undefined);
                setSearching(true);
              }}
            >
              <RotateCw /> {t("again")}
            </Button>
          </>
        )}
      </div>
    </div>
  );
}
