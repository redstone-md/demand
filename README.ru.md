<div align="center">

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero-ru.webp">
  <img src="docs/assets/hero-ru-live.webp" alt="Demand: игровой сервер спит, пока не зайдёт друг" width="100%">
</picture>

[English](README.md) · **Русский**

[![Релиз](https://img.shields.io/github/v/release/redstone-md/demand?label=%D1%80%D0%B5%D0%BB%D0%B8%D0%B7&color=006239)](https://github.com/redstone-md/demand/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/redstone-md/demand/ci.yml?branch=main&label=CI)](https://github.com/redstone-md/demand/actions)
[![Лицензия](https://img.shields.io/badge/%D0%BB%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-AGPL--3.0-006239)](LICENSE)

Demand держит игровые и голосовые серверы включёнными, только пока в них
играют. Сервер просыпается, когда заходит друг, а когда выходит последний,
сохраняет бэкап и засыпает. Поэтому бесплатных кредитов облака, небольшого VPS
или домашнего компьютера хватает на месяцы вечеров с друзьями.

**[Сайт](https://redstone-md.github.io/demand/ru/) · [Быстрый старт](#быстрый-старт) · [Как это работает](#как-это-работает) · [Документация](docs/README.ru.md) · [Изменения](CHANGELOG.md)**

</div>

## Содержание

- [Как это работает](#как-это-работает)
- [Панель](#панель)
- [Возможности](#возможности)
- [Один адрес, любая машина](#один-адрес-любая-машина)
- [Быстрый старт](#быстрый-старт)
- [Статус](#статус)
- [Структура проекта](#структура-проекта)
- [Документация](#документация)
- [Как внести вклад](#как-внести-вклад)
- [Лицензия](#лицензия)

## Как это работает

<img src="docs/assets/day-ru.webp" alt="Сутки одного сервера: он спит, в 19:00 просыпается от входа друга и в 22:00 снова засыпает. Работал 3 часа вместо 24." width="100%">

1. **Друг заходит** по обычному адресу. В Minecraft он ждёт на маленьком острове и сам попадает на сервер, в других играх заходит ещё раз, когда сервер запустится.
2. **Demand выбирает машину:** сначала вашу, это бесплатно, потом ту, что создаст в вашем облаке.
3. **Все вышли,** сервер останавливается, а зашифрованный бэкап уходит в ваше хранилище. Облачную машину можно удалять до следующего раза или оставлять её диск, чтобы запуск был быстрее.

В Minecraft Java, Rust и Valheim можно выбрать, кто будит сервер: любой или только игроки из
списка. В других играх его будит любое подключение.

## Панель

<img src="docs/assets/panel-ru.webp" alt="Список серверов в панели и консоль работающего сервера Minecraft на телефоне" width="100%">

<table>
<tr>
<td width="50%"><img src="docs/assets/source/shots/console-ru.webp" alt="Консоль работающего сервера с нагрузкой и игроками"></td>
<td width="50%"><img src="docs/assets/source/shots/games-ru.webp" alt="Каталог игр"></td>
</tr>
</table>

На русском и английском, на компьютере и на телефоне, куда ставится как приложение.

## Возможности

- **218 игр в каталоге:** Minecraft со всеми популярными загрузчиками, Rust, Valheim, Palworld, Satisfactory, Project Zomboid, TeamSpeak и другие, всего 267 встроенных egg. Любой другой egg Pterodactyl или Pelican можно [импортировать](docs/domains/games.md).
- **Моды и плагины без ручной возни:** [сборки](docs/domains/modpacks.md) с Modrinth, CurseForge, FTB и Technic, плагины с Modrinth и [плагины uMod для Rust](docs/domains/rust-plugins.md) с настройками и правами. Мод, из-за которого сервер падает при запуске, отключается сам, если он не нужен другим модам или миру.
- **Бэкапы, которым можно верить:** зашифрованные, в формате restic, в S3, Google Диск, Dropbox, OneDrive, Яндекс Диск или на локальный диск. Примерно раз в неделю Demand [пробно их восстанавливает](docs/domains/storage.md), а [`demand-restore`](docs/domains/restore.md) вернёт их даже без Demand.
- **Несколько миров на одном сервере:** [переключение сохранений](docs/domains/saves.md) за секунды, импорт мира из ZIP и установка карт с CurseForge.
- **Друзья с теми правами, что вы дали:** [приглашение по ссылке](docs/domains/identity.md), от игрока, который может только запускать сервер, до совладельца.
- **Лаунчер для игроков:** в [Relic](https://github.com/redstone-md/relic) достаточно нажать «Играть», а игра, моды и Java [поставятся сами](docs/domains/launcher.md).
- **Всё видно:** нагрузка на процессор, память, диск и сеть прямо в панели, а падения, неудачные бэкапы и конец кредитов приходят [в Telegram или Discord](docs/domains/notifications.md).
- **Управление через ИИ-агентов:** почти все действия панели есть в [API и MCP](docs/api.md) со входом через OAuth.

## Один адрес, любая машина

<img src="docs/assets/network-ru.webp" alt="Игроки из трёх стран заходят по одному адресу, и мост страны игрока ведёт его на машину, где сейчас мир" width="100%">

- **Ваши машины работают вместе.** Сервер [переезжает вместе с миром](docs/domains/moves.md) туда, где есть место, а если машина выключилась, выручает запасная копия. Подходит Linux с Docker или Podman, x86-64 или ARM.
- **[Мосты](docs/domains/bridges.md)** дают домашнему серверу публичный адрес без проброса портов. Их может быть до пяти, и [одно доменное имя](docs/domains/domains.md) ведёт каждого игрока на мост его страны.
- **Облака:** AWS и Google Cloud, на вашем аккаунте и ваших кредитах.
- **Дополнительные порты** для голосовых модов, Geyser или веб-карты тоже идут через мосты.

## Быстрый старт

На Linux-машине, которая всегда включена (небольшой VPS, домашний сервер, NAS):

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh | sudo sh
```

Скрипт задаст два вопроса, проверит машину, поставит недостающее и покажет
ссылку. Она открывает мастер настройки: он расскажет, как устроен Demand, и
поможет с аккаунтом, машинами, бэкапами и первым сервером. Домен не
обязателен. Та же команда обновляет Demand.

Docker Compose вручную, Unraid, установка без вопросов, PostgreSQL и релизы:
[docs/deployment.md](docs/deployment.md).

### Из исходников

Нужны Rust 1.88+ и Node.js 22.

```bash
git clone https://github.com/redstone-md/demand.git
cd demand/crates/control
npm install
npm run ui
npm run dev
```

Затем откройте http://localhost:3000. Подробнее: [docs/getting-started.md](docs/getting-started.md).

## Статус

Текущая версия — 0.2.9. До 1.0 младшие версии могут менять
настройки и API. Спотовые машины AWS и всё, что связано с Google Cloud,
ещё не проверены на настоящем аккаунте. Другие облака, хранилище SFTP и облачная
версия Demand есть в [плане](docs/roadmap.md). Все изменения записаны в
[истории](CHANGELOG.md).

## Структура проекта

```
crates/
├── control/    # приложение volt.rs: интерфейс на React и домены на Rust
├── agent/      # demand-agent: регистрирует машину и держит её на связи
├── backup-core/ # репозитории бэкапов, общие для агента и demand-restore
├── eggs/       # eggs Pterodactyl и Pelican, разобранные в одну модель
├── oauth-clients/ # встроенные OAuth-клиенты Demand, общие для control и demand-restore
├── edge/       # (в планах) постоянный адрес, пробуждение при входе, ретрансляция TCP/UDP
├── protocol/   # gRPC-схема между агентом и шлюзом
├── providers/  # адаптеры облаков: AWS EC2, Google Compute Engine; дальше хранилища
├── restore/    # demand-restore: восстановление бэкапов без Demand
└── saas/       # (в планах) оплата и маркетплейс, только в облачной версии
site/           # сайт
```

## Документация

- [Быстрый старт](docs/getting-started.md)
- [Конфигурация](docs/configuration.md)
- [Архитектура](docs/architecture.md)
- [Редакции](docs/editions.md)
- [Развёртывание](docs/deployment.md)
- [API и MCP](docs/api.md)
- [План](docs/roadmap.md)
- [Домены](docs/README.ru.md)
- [Решения (ADR)](docs/adr/)
- [История изменений](CHANGELOG.md)

## Как внести вклад

1. Создайте ветку: `feature/short-description` ([Conventional Branch](https://conventional-branch.github.io/)).
2. Пишите коммиты по [Conventional Commits](https://www.conventionalcommits.org/): `feat(agent): add a2s player query`.
3. Запустите `cargo fmt --all --check`, `cargo clippy --workspace -- -D warnings` и `npm run typecheck` в `crates/control`.
4. Обновляйте `docs/`, `CHANGELOG.md` и оба README, когда меняется поведение.
5. Откройте pull request в `main`.

## Лицензия

[AGPL-3.0](LICENSE): Demand можно свободно использовать, менять и распространять;
кто даёт другим изменённую версию, в том числе по сети, открывает им её код.
Исключения и части под другими лицензиями: [NOTICE.md](NOTICE.md).
