# shellcheck shell=sh disable=SC2154
# Docker, installed the way its makers or the distribution say, after asking.
# The flags and shared variables come from panel.sh.

docker_by_distribution() {
    # shellcheck source=/dev/null
    family=$(. /etc/os-release 2>/dev/null && printf ' %s %s ' "${ID:-}" "${ID_LIKE:-}")
    case "$family" in
        *' arch '*) pacman -Sy --noconfirm --needed docker docker-compose ;;
        *' alpine '*) apk add --no-cache docker docker-cli-compose ;;
        *suse*) zypper --non-interactive install docker docker-compose ;;
        *' rocky '* | *' almalinux '* | *' ol '*)
            # get.docker.com leaves these out; Docker's CentOS packages are the ones they use.
            dnf -y install dnf-plugins-core
            dnf config-manager --add-repo https://download.docker.com/linux/centos/docker-ce.repo
            dnf -y install docker-ce docker-ce-cli containerd.io docker-compose-plugin
            ;;
        *)
            fetch https://get.docker.com "$parts/get-docker.sh"
            sh "$parts/get-docker.sh"
            ;;
    esac
}

start_docker() {
    if has systemctl; then
        systemctl enable --now docker >/dev/null 2>&1 || true
    elif has rc-update; then
        rc-update add docker default >/dev/null 2>&1 || true
        service docker start >/dev/null 2>&1 || true
    fi
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        docker info >/dev/null 2>&1 && return 0
        sleep 1
    done
}

ensure_docker() {
    if ! has docker; then
        if [ "$install_docker" = 0 ]; then
            [ "$interactive" = 1 ] || die "Docker is missing; run this again with --install-docker"
            tell 'Demand runs in Docker, which is not here yet.' 'Demand работает в Docker, а его здесь пока нет.'
            yes_no y 'Install Docker now?' 'Установить Docker сейчас?' ||
                fail 'Install Docker and run this again: https://docs.docker.com/engine/install/' \
                    'Установите Docker и запустите снова: https://docs.docker.com/engine/install/'
        fi
        tell 'Installing Docker, this takes a minute or two…' 'Устанавливаю Docker, это минута-две…'
        docker_by_distribution >"$dir/docker-install.log" 2>&1 || {
            tail -n 5 "$dir/docker-install.log" >&2
            fail 'Docker could not be installed; the log is %s' 'Docker не установился, журнал: %s' "$dir/docker-install.log"
        }
        rm -f "$dir/docker-install.log"
    fi
    docker info >/dev/null 2>&1 || start_docker
    docker info >/dev/null 2>&1 || fail 'Docker is installed but does not run. Start it and run this again.' \
        'Docker установлен, но не запущен. Запустите его и повторите установку.'
    docker compose version >/dev/null 2>&1 ||
        fail 'Docker Compose is missing. Install the package docker-compose-plugin (or docker-compose-v2) and run this again.' \
            'Нет Docker Compose. Установите пакет docker-compose-plugin (или docker-compose-v2) и повторите.'
    good 'Docker is ready' 'Docker готов'
}
