# shellcheck shell=sh disable=SC2154
# The settings in .env, the containers, this machine's agent, and the link at the end.
# The flags and shared variables come from panel.sh.

AGENT_UNIT=/etc/systemd/system/demand-agent.service

secret() { head -c "$1" /dev/urandom | base64 | tr -d '\n'; }

get_var() { sed -n "s/^$1=//p" .env 2>/dev/null | head -n 1; }

# Sets KEY=VALUE in .env, replacing the line when the key is there.
set_var() {
    if grep -q "^$1=" .env; then
        sed "s|^$1=.*|$1=$2|" .env >.env.new && mv .env.new .env
    else
        printf '%s=%s\n' "$1" "$2" >>.env
    fi
}

# Sets KEY only when it is empty, so secrets survive a second run.
set_once() { grep -q "^$1=." .env || set_var "$1" "$2"; }

read_settings() {
    fresh=1 app_url='' web_port=8080 gateway_port=8443
    [ -f .env ] || return 0
    fresh=0
    app_url=$(get_var APP_URL)
    web_port=$(get_var DEMAND_WEB_PORT) gateway_port=$(get_var DEMAND_GATEWAY_PORT)
    web_port=${web_port:-8080} gateway_port=${gateway_port:-8443}
    if [ "$lan" = 0 ] && [ -z "$domain" ]; then domain=$(get_var DEMAND_DOMAIN); fi
    [ -n "$games" ] || case "$(get_var COMPOSE_FILE)" in *compose.games.yaml*) games=1 ;; *) games=0 ;; esac
    tell 'Demand is already here: updating it. Your settings stay.' 'Demand уже установлен: обновляю. Настройки сохранятся.'
}

ask_settings() {
    [ "$fresh" = 1 ] || return 0
    if [ "$interactive" = 0 ]; then
        [ -n "$domain" ] || [ "$lan" = 1 ] || { usage >&2; die "without a terminal it needs --domain or --lan"; }
        games=${games:-0}
        return 0
    fi
    if [ -z "$domain" ] && [ "$lan" = 0 ]; then
        heading 'How will you open Demand?' 'Как вы будете открывать Demand?'
        tell 'If you own a domain name, type it, such as demand.example.com. Friends can then open it from anywhere.' \
            'Если у вас есть домен, введите его, например demand.example.com. Тогда панель откроется откуда угодно.'
        tell 'No domain? Press Enter: it opens by the address of this machine.' 'Нет домена? Нажмите Enter: откроется по адресу этой машины.'
        while :; do
            question "  $(tr_ 'Domain' 'Домен') [$(own_address)]:" ''
            # A pasted link is meant as its name.
            domain=$(printf '%s' "$answer" | sed 's|^[a-z]*://||; s|/.*$||')
            [ -n "$domain" ] || break
            valid_domain "$domain" && printf '%s' "$domain" | grep -q '[.].*[A-Za-z]' && break
            warn 'That is not a name such as demand.example.com.' 'Это не похоже на имя вроде demand.example.com.'
        done
        if [ -z "$domain" ] && ! is_private "$(own_address)"; then
            warn 'This machine is on the open internet, and without a domain your password travels unprotected. A domain is better here.' \
                'Эта машина доступна из интернета, а без домена пароль передаётся без защиты. Здесь лучше с доменом.'
        fi
    fi
    if [ -z "$games" ]; then
        heading 'Shall games run on this machine too?' 'Запускать игры и на этой машине?'
        tell 'You can add more computers later, and Demand picks a free one each time.' \
            'Потом можно добавить ещё компьютеры, Demand сам выберет свободный.'
        if yes_no y 'Run games here' 'Запускать игры здесь'; then games=1; else games=0; fi
    fi
}

write_settings() {
    heading 'Installing Demand' 'Устанавливаю Demand'
    # .env holds secrets: every file from here on is private to root.
    umask 077
    for file in compose.yaml compose.caddy.yaml compose.postgres.yaml compose.games.yaml .env.example; do
        fetch "$source_url/$file" "$file"
    done
    [ -f .env ] || cp .env.example .env
    set_once VOLT_SECRET "$(secret 48)"
    set_var DEMAND_WEB_PORT "$web_port"
    set_var DEMAND_GATEWAY_PORT "$gateway_port"
    files=compose.yaml
    if [ -n "$domain" ]; then
        app_url=https://$domain
        files=$files:compose.caddy.yaml
    elif [ "$fresh" = 1 ] || [ -z "$app_url" ] || [ "$lan" = 1 ]; then
        app_url=http://$(own_address):$web_port
    fi
    set_var DEMAND_DOMAIN "$domain"
    set_var APP_URL "$app_url"
    host=${app_url#*://}
    [ "$gateway_port" = 8443 ] || set_once GATEWAY_URL "https://${host%%[:/]*}:$gateway_port"
    if [ "$postgres" = 1 ] || grep -q '^COMPOSE_FILE=.*compose.postgres.yaml' .env; then
        set_once POSTGRES_PASSWORD "$(secret 24 | tr -dc 'A-Za-z0-9')"
        files=$files:compose.postgres.yaml
    fi
    # The service stays as it is where agent.sh installed one.
    if [ "$games" = 1 ] && [ ! -f "$AGENT_UNIT" ]; then
        files=$files:compose.games.yaml
        set_var COMPOSE_PROFILES agent
    fi
    set_var COMPOSE_FILE "$files"
    # Set on every run, so a re-run with another --version, or none, moves off an earlier pin.
    image_tag=${version#v}
    set_var DEMAND_IMAGE "ghcr.io/redstone-md/demand:$image_tag"
    set_var DEMAND_AGENT_IMAGE "ghcr.io/redstone-md/demand-agent:$image_tag"
    chmod 600 .env
}

start_panel() {
    if [ "$pull" = 1 ]; then
        tell 'Downloading…' 'Скачиваю…'
        docker compose pull --quiet || fail 'The download failed. Check the internet connection and run this again.' \
            'Не удалось скачать. Проверьте интернет и запустите снова.'
    fi
    tell 'Starting…' 'Запускаю…'
    services=control
    [ -z "$domain" ] || services='control caddy'
    # shellcheck disable=SC2086 # One or two service names.
    docker compose up -d --remove-orphans --wait --wait-timeout 180 $services >"$parts/up.log" 2>&1 || {
        cat "$parts/up.log" >&2
        docker compose logs --tail 20 control >&2 || true
        fail 'Demand did not start; the lines above say why.' 'Demand не запустился; причина в строках выше.'
    }
    good 'Demand is running' 'Demand работает'
}

# Asks the panel's own command line, inside its container.
panel() { docker compose exec -T control demand-setup "$@"; }

agent_state() {
    state=$(get_var DEMAND_AGENT_DIR)
    printf '%s/agent.json' "${state:-/var/lib/demand-agent}"
}

# Joins this machine with a one-time token the panel issues over the local container. It dials the address
# players will use, because that is the one the panel shows them; from behind a router that turns such
# connections away it falls back to the machine's own address.
join_with() {
    token=$(panel machine "$(hostname)") || return 1
    for host in "$domain" "$(own_address)"; do
        [ -n "$host" ] || continue
        if "$@" "https://$host:$gateway_port" "$token" >>"$parts/join.log" 2>&1; then return 0; fi
    done
    cat "$parts/join.log" >&2
    return 1
}
join_container() { timeout 60 docker compose run --rm -T agent join "$@"; }
join_service() {
    # shellcheck disable=SC2086 # Empty or two words.
    sh "$dir/agent.sh" $agent_version --join "$@"
}

start_games() {
    agent_version=
    [ "$version" = latest ] || agent_version="--version $version"
    joined=0
    [ ! -f "$(agent_state)" ] || joined=1
    if [ "$fresh" = 1 ] && [ "$joined" = 1 ]; then
        warn 'This machine already belongs to a Demand panel, so it was not added to this one.' \
            'Эта машина уже принадлежит какой-то панели Demand, поэтому сюда она не добавлена.'
        [ -f "$AGENT_UNIT" ] || docker compose up -d agent >/dev/null 2>&1
        return 0
    fi
    if [ "$joined" = 0 ] && ! docker compose exec -T control sh -c 'command -v demand-setup' >/dev/null 2>&1; then
        warn 'This version cannot add the machine by itself: open Machines, Add machine.' \
            'Эта версия не умеет добавлять машину сама: откройте «Машины», «Добавить машину».'
        return 0
    fi
    if [ -f "$AGENT_UNIT" ]; then
        fetch "$source_url/install/agent.sh" agent.sh
        # shellcheck disable=SC2086 # Empty or two words.
        if [ "$joined" = 1 ]; then sh agent.sh --no-join $agent_version >/dev/null; else join_with join_service; fi || games=failed
    else
        [ "$joined" = 1 ] || join_with join_container || games=failed
        [ "$games" = failed ] || docker compose up -d agent >"$parts/up.log" 2>&1 || { cat "$parts/up.log" >&2; games=failed; }
    fi
    if [ "$games" = failed ]; then
        warn 'This machine could not be added; the panel works, and you can add it there under Machines.' \
            'Машину не удалось добавить; панель работает, добавьте машину там в разделе «Машины».'
    else
        good 'This machine runs games' 'Эта машина запускает игры'
    fi
}

# The certificate takes a few seconds, and a closed port is the usual reason it never comes.
wait_for_domain() {
    tell 'Getting the certificate for %s…' 'Получаю сертификат для %s…' "$domain"
    for _ in 1 2 3 4 5 6 7 8 9 10 11 12; do
        if fetch "$app_url" /dev/null 2>/dev/null; then
            good '%s opens' '%s открывается' "$app_url"
            return 0
        fi
        sleep 3
    done
    warn '%s does not open yet. Check that its name leads here and that ports 80 and 443 are open in the firewall or router.' \
        '%s пока не открывается. Проверьте, что имя ведёт сюда, а порты 80 и 443 открыты в брандмауэре или роутере.' "$app_url"
}

finish() {
    [ -z "$domain" ] || wait_for_domain
    link=$(panel link 2>/dev/null || true)
    if [ -n "$link" ]; then
        [ "$lang" = en ] || link=$(printf '%s' "$link" | sed "s|/setup?|/$lang/setup?|")
        heading 'Almost done. Open this link to set Demand up:' 'Почти готово. Откройте эту ссылку, чтобы всё настроить:'
        printf '\n    %s%s%s%s\n\n' "$bold" "$green" "$link" "$plain"
        tell 'The link is only for you: whoever opens it first owns this Demand.' 'Ссылка только для вас: кто откроет её первым, тот и хозяин.'
        tell 'Lost it? Run: %s' 'Потеряли? Выполните: %s' "cd $dir && docker compose exec control demand-setup link"
    else
        heading 'Done. Demand is at %s' 'Готово. Demand здесь: %s' "$app_url"
    fi
    tell 'To update, run the same command again. Settings and secrets: %s' 'Для обновления запустите ту же команду. Настройки и секреты: %s' "$dir/.env"
    say ''
}
