<div align="center">

<img src="docs/assets/banner.svg" alt="Demand" width="100%">

[English](README.md) · **Русский**

[![CI](https://img.shields.io/github/actions/workflow/status/redstone-md/demand/ci.yml?branch=main&label=CI)](https://github.com/redstone-md/demand/actions)

Demand запускает игровые и голосовые серверы только на время игры. Сервер
спит зашифрованным снапшотом в вашем хранилище, просыпается, когда друг
подключается, и выключается, когда никого нет. Поэтому бесплатных кредитов
облака или небольшой VPS хватает на месяцы вечеров с друзьями. Можно
поставить у себя на любой Linux или NAS, а можно пользоваться облачной
версией.

</div>

## Содержание

- [Возможности](#возможности)
- [Статус](#статус)
- [Быстрый старт](#быстрый-старт)
- [Структура проекта](#структура-проекта)
- [Документация](#документация)
- [Как внести вклад](#как-внести-вклад)
- [Лицензия](#лицензия)

## Возможности

- **Любая игра из egg:** 175 уже встроены (Minecraft ванильный и с модами, игры через SteamCMD, TeamSpeak, Mumble), а любой другой egg Pterodactyl или Pelican можно импортировать.
- **Платите только за время игры:** сервер засыпает после ухода последнего игрока или сохраняет бэкап на ваш диск и удаляет облачную машину; следующий игрок при подключении создаёт машину, бэкап восстанавливается, и можно играть.
- **Пробуждение при входе:** в Minecraft игрок видит «Sleeping — join to start», и сервер запускается, как только он подключается.
- **Мосты:** постоянно включённая машина, например Oracle Always Free, даёт серверу постоянный публичный адрес, передаёт игроков на домашнюю машину по нескольким мультиплексированным mTLS-каналам с PROXY protocol v2 и будит сервер при подключении.
- **Ваши облака и ваши машины:** GCP, Azure, AWS, Yandex Cloud, Hetzner и другие на ваших кредитах — или домашний ПК, NAS, VPS; свои машины используются первыми и бесплатно.
- **Плагины и моды из Modrinth:** поиск, установка с зависимостями, обновление, выключение и удаление со страницы сервера; каждая загрузка сверяется с хешем.
- **Несколько миров на одном сервере:** переключение между сохранениями за секунды, импорт мира из ZIP и установка карт Minecraft с CurseForge.
- **Бэкапы куда удобно:** зашифрованные снапшоты в формате restic после каждой остановки и по кнопке — в S3, R2, B2, MinIO, на локальный диск, в Google Диск, Dropbox, OneDrive, Яндекс Диск или во встроенное хранилище Demand; дальше SFTP.
- **Восстановление без Demand:** `demand-restore` возвращает бэкапы сервера по набору для восстановления и доступу к вашему хранилищу, даже если инстанс Demand или весь его сервер потерян.
- **Командный доступ по приглашению:** друзья регистрируются по ссылке-приглашению с пресетом от «Игрока» до «Владельца» или с выбранными правами на конкретные серверы; пригласившего вас нельзя удалить.
- **Свой домен, по желанию:** подключите зону Cloudflare и задайте каждому серверу имя в его настройках, например `smp.example.com`, с SRV-записью для Minecraft Java; записи обновляются, когда у машины меняется IP.
- **Несколько игр на одной машине:** все миры хранятся, запущена одна игра, и можно переключиться на другую, когда в текущей никого нет.
- **Минимум ресурсов:** на выделенных машинах нет Docker, агент рассчитан на 15 МБ памяти, поэтому хватает машины 1 vCPU / 1 ГБ.
- **Установка в один клик:** Unraid, TrueNAS, CasaOS, Umbrel, Proxmox и Docker Compose.

## Статус

Ранняя разработка. Control plane уже работает: аккаунты, каталог игр и
настройки серверов; машины подключаются через `demand-agent` и запускают игры
в Docker, а машины AWS и Google Cloud создаются из консоли, без игроков засыпают или
удаляются после бэкапа и создаются снова, когда подключается игрок. Снапшоты сохраняются в S3-совместимое хранилище или
на локальный диск и восстанавливаются со страницы сервера. Дальше по
[плану](docs/roadmap.md) идёт edge.
Архитектура описана в [docs/](docs/).

## Быстрый старт

### На сервере с доменом

Направьте домен на сервер, откройте порты 80, 443 и 8443, затем:

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh \
  | sudo sh -s -- --domain demand.example.com
```

Скрипт ставит панель через Docker Compose и Caddy с HTTPS. Зарегистрируйтесь
на `https://demand.example.com` (первый аккаунт становится администратором),
откройте «Машины» → «Добавить машину» и выполните показанную команду на каждой
машине, где будут работать игры.

### Docker Compose

```bash
git clone https://github.com/redstone-md/demand.git
cd demand/deploy
cp .env.example .env    # в VOLT_SECRET вставьте вывод openssl rand -base64 48
docker compose up -d
```

Откройте http://localhost:8080. HTTPS, агенты, PostgreSQL, Unraid и релизы
описаны в [docs/deployment.md](docs/deployment.md).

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

Пока не выбрана, см. [ADR 0007](docs/adr/0007-open-core.md).
