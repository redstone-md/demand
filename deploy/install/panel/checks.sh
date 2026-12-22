# shellcheck shell=sh disable=SC2154
# What usually goes wrong, found before anything is installed.
# The flags and shared variables come from panel.sh.

# This machine's own address in its network.
own_address() {
    address=
    if has ip; then
        address=$(ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p' | head -n 1)
    fi
    [ -n "$address" ] || address=$(hostname -I 2>/dev/null | awk '{ print $1 }')
    [ -n "$address" ] || address=$(hostname -i 2>/dev/null | awk '{ print $1 }')
    printf '%s' "${address:-127.0.0.1}"
}

is_private() {
    case "$1" in
        10.* | 127.* | 192.168.* | 169.254.*) return 0 ;;
        172.1[6-9].* | 172.2[0-9].* | 172.3[01].*) return 0 ;;
        100.6[4-9].* | 100.[7-9][0-9].* | 100.1[01][0-9].* | 100.12[0-7].*) return 0 ;;
    esac
    return 1
}

# The kernel's own list, so neither ss nor netstat is needed. State 0A is LISTEN.
port_busy() {
    hex=$(printf '%04X' "$1")
    cat /proc/net/tcp /proc/net/tcp6 2>/dev/null |
        awk -v port=":$hex" '$4 == "0A" && substr($2, length($2) - 4) == port { found = 1 } END { exit !found }'
}

port_owner() {
    has ss || return 0
    ss -ltnpH "sport = :$1" 2>/dev/null | sed -n 's/.*users:(("\([^"]*\)".*/ (\1)/p' | head -n 1
}

free_port() {
    port=$1
    while port_busy "$port"; do port=$((port + 1)); done
    printf '%s' "$port"
}

go_on_anyway() {
    [ "$interactive" = 1 ] || return 0
    yes_no n 'Go on anyway?' 'Всё равно продолжить?' || exit 1
}

check_machine() {
    heading 'Checking this machine' 'Проверяю эту машину'
    case "$(uname -m)" in
        x86_64 | amd64 | aarch64 | arm64) ;;
        *) fail 'This processor (%s) is not supported: Demand runs on x86_64 and arm64.' \
            'Этот процессор (%s) не поддерживается: Demand работает на x86_64 и arm64.' "$(uname -m)" ;;
    esac
    # An installed panel has shown that it fits.
    [ "$fresh" = 1 ] || return 0
    memory=$(awk '/^MemTotal:/ { print int($2 / 1024) }' /proc/meminfo)
    disk=$(df -Pm "$dir" | awk 'NR == 2 { print int($4 / 1024) }')
    need_memory=700 need_disk=3
    if [ "$games" = 1 ]; then need_memory=2800 need_disk=10; fi
    if [ "$memory" -lt "$need_memory" ]; then
        if [ "$games" = 1 ]; then
            warn 'Only %s MB of memory: too little for most games. The panel is fine; you can add a stronger computer later.' \
                'Всего %s МБ памяти: для большинства игр мало. Панели хватит, а компьютер помощнее можно добавить потом.' "$memory"
        else
            warn 'Only %s MB of memory: the panel may run out of it.' 'Всего %s МБ памяти: панели может не хватить.' "$memory"
        fi
        go_on_anyway
    fi
    if [ "$disk" -lt "$need_disk" ]; then
        warn 'Only %s GB free on the disk; %s GB or more is better.' 'На диске свободно всего %s ГБ, лучше от %s ГБ.' "$disk" "$need_disk"
        go_on_anyway
    fi
    good '%s MB of memory, %s GB free on the disk' 'Память: %s МБ, свободно на диске: %s ГБ' "$memory" "$disk"
}

# A running Demand holds its own ports.
check_ports() {
    if [ "$fresh" = 0 ] && [ -n "$(docker compose ps -q control 2>/dev/null)" ]; then return 0; fi
    if [ -n "$domain" ]; then
        for port in 80 443; do
            port_busy "$port" || continue
            fail 'Port %s is already used by another program%s. Stop it and run this again, or put Demand behind it: %s' \
                'Порт %s уже занят другой программой%s. Остановите её и запустите установку снова или поставьте Demand за ней: %s' \
                "$port" "$(port_owner "$port")" "$DOCS_URL"
        done
    else
        wanted=$web_port
        web_port=$(free_port "$wanted")
        [ "$web_port" = "$wanted" ] || warn 'Port %s is taken, so the panel uses %s.' 'Порт %s занят, поэтому панель займёт %s.' "$wanted" "$web_port"
    fi
    wanted=$gateway_port
    gateway_port=$(free_port "$wanted")
    [ "$gateway_port" = "$wanted" ] || warn 'Port %s is taken, so machines connect on %s.' 'Порт %s занят, поэтому машины подключаются к %s.' "$wanted" "$gateway_port"
    good 'The ports are free' 'Порты свободны'
}

domain_address() {
    if has getent; then
        getent ahostsv4 "$domain" 2>/dev/null | awk 'NR == 1 { print $1 }'
    else
        nslookup "$domain" 2>/dev/null | awk '/^Name:/ { seen = 1 } seen && /^Address/ { print $NF; exit }'
    fi
}

check_domain() {
    while :; do
        points_to=$(domain_address)
        if [ -z "$points_to" ]; then
            warn '%s does not exist yet. Where you bought the name, add an A record with the public address of this machine%s.' \
                '%s пока никуда не ведёт. Там, где куплен домен, добавьте запись A с публичным адресом этой машины%s.' \
                "$domain" "$(is_private "$(own_address)" || printf ' (%s)' "$(own_address)")"
        elif [ "$points_to" = "$(own_address)" ]; then
            good '%s leads to this machine' '%s ведёт на эту машину' "$domain"
            return 0
        elif is_private "$(own_address)"; then
            # Behind a router or a cloud's NAT the public address is not on this machine.
            tell '%s leads to %s. That must be the public address of this machine or of its router.' \
                '%s ведёт на %s. Это должен быть публичный адрес этой машины или её роутера.' "$domain" "$points_to"
            return 0
        else
            warn '%s leads to %s, but this machine is %s.' '%s ведёт на %s, а адрес этой машины %s.' "$domain" "$points_to" "$(own_address)"
        fi
        [ "$interactive" = 1 ] || return 0
        question "  $(tr_ 'Enter checks again, s goes on without it' 'Enter проверит снова, s продолжит так'):" ''
        case "$answer" in s | S | ы | Ы) return 0 ;; esac
    done
}
