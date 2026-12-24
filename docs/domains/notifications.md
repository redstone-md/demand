# Notifications

Demand writes to the owner's Telegram or Discord when something happens to a
server or a machine. The code is in `crates/control/server/notifications`, the
page is **Notifications** in the sidebar.

## Channels

A channel is one place Demand writes to. An account has up to 10. Each has a
name, a switch, the language of its messages (English or Russian) and the kinds
of events it gets. A new channel starts in the language of the page it was added
from.

### Telegram

Messages come from a bot the owner makes, so Demand runs no bot of its own.

1. Send `/newbot` to [@BotFather](https://t.me/BotFather) and paste the token.
2. Press **Open the bot** and Start, or **Add to a group**.

Demand finds the chat itself: while the page is open, it calls `getUpdates` every
3 seconds, for about 5 minutes. Both buttons carry a code of the channel
(`t.me/<bot>?start=<code>`). A chat that sent the code is taken at once. Any other
chat that wrote to the bot is only offered, and the owner picks it, because
everybody can find a bot and write to it.

A bot that another program already uses (a webhook is set, or it is polled) cannot
be asked for its chats: make a separate one for Demand.

### Discord

Paste a channel's webhook URL (channel settings, Integrations, Webhooks). A first
message is sent before the channel is saved.

Only `https://discord.com/api/webhooks/<id>/<token>` is accepted, also on
`discordapp.com` and with `ptb.` or `canary.` in front. Demand keeps the id and the
token and builds the address itself, and it follows no redirects, so a pasted URL
cannot point the panel at another host.

## Events

| Kind | Sent when | At most once in |
|---|---|---|
| A server crashes | it crashed (with the attempt when Demand starts it again), its installation failed, Demand gave up after 3 restarts, or there is no memory to start it again | 30 minutes, each of the four |
| A backup fails | a backup, also the one after a stop, failed or could not be started; or a check found that the latest one would not restore | 6 hours, each of the two |
| A cloud machine fails | it could not be created or started, or its agent did not connect | 30 minutes |
| A machine goes offline | the owner's own machine was away for 5 minutes while a server ran on it; and when it is back | 30 minutes |
| A disk is nearly full | less than a tenth and less than 10 GiB of the machine's disk is free | a day |
| Credits run out | less than a fifth of a cloud account's entered credits is left; and when none are | once for the credits entered |
| A player wakes a server | somebody joined a sleeping server; off by default | 5 minutes |
| The server is ready | it is online after such a join; off by default | 5 minutes |

The limits count per server, machine or cloud account, and they survive a restart
of the panel. An event that no channel wants is not counted as sent.

Everything but credits is told by the code where it happens. Credits are used up by
time, so nothing happens at that moment: they are looked at every 10 minutes, and
are an estimate, as on the Clouds page.

## Delivery

An event never waits for its messages: `Notifier::tell` returns at once and the
rest runs in the background.

- A request has 15 seconds. When the service does not answer, the message is
  tried again after 5 s, 30 s, 2 min and 10 min, then dropped.
- When Telegram or Discord asks to wait, Demand waits that long; the message is
  dropped if that is more than an hour.
- A channel gets its messages one after another. More than 20 waiting ones are
  dropped.
- When the service refuses for good (the bot was blocked or removed, the chat is
  gone, the token was revoked, the webhook was deleted), the channel is marked with
  the reason and not tried again. A test message that gets through clears the mark.

Messages waiting to be sent are in memory: a restart of the panel loses them.

## Secrets and names

- Bot tokens and webhooks are sealed with the instance's master key, like
  [cloud keys](compute.md#credentials). The panel never shows them again.
- Both are part of the URL Demand calls, so errors of the HTTP client, which name
  the URL, are replaced before they reach a log or a page.
- Names of servers and machines cannot carry markup or mentions: they are escaped,
  put in `<code>` for Telegram, and Discord gets an empty `allowed_mentions`.

## Access

Channels belong to an account and tell only what that account owns. Members of a
team see and change their own channels, not the owner's, and are not told about
servers shared with them; see [identity.md](identity.md). Deleting an account
deletes its channels.

## Limits

- Who woke a server is not known: the message says somebody joined.
- A cloud machine that drops off while a server runs is not reported, since Demand
  turns these machines on and off itself.
- A panel that restarts while a machine is away forgets that it was away.
- A failed restore is not reported: whoever started it sees it on the page.
- Of two crashes within 30 minutes only the first is sent, also when the server was
  started by hand in between.

## Adding an event

1. Add it to `What` in `domain/event.rs`, with its rule in `What::rule` (kind, code,
   how long it stays quiet) and its texts in `domain/words.rs`.
2. Call `Notifier::tell` where it happens.

An event with a switch of its own also needs an `EventKind` and its label under
`kinds` in `lib/i18n/messages/notifications/`. A missing piece does not compile.
