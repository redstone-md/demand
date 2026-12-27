#!/bin/sh
# Installs demand-agent as a systemd service and enrols this machine with a Demand control plane.
#
#   curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/agent.sh \
#     | sudo sh -s -- --join https://demand.example:8443 dmd1_...
#
# The two values after --join are the ones Machines -> Add machine shows. Running it again upgrades the
# binary and rewrites the unit; an enrolled machine keeps its enrolment.
#
# The agent runs as root: it hands game folders to the game containers' user with chown, and it drives Docker
# or Podman through a socket that is root-equivalent, so an own user for it would gain nothing.
set -eu

REPO_URL=https://github.com/redstone-md/demand
BIN=/usr/local/bin/demand-agent
STATE=/var/lib/demand-agent
UNIT=/etc/systemd/system/demand-agent.service

gateway=
token=
version=latest
base_url=${DEMAND_AGENT_BASE_URL:-}
install=
engine=
join=1
uninstall=0
purge=0

usage() {
    cat <<'EOF'
Usage: agent.sh [options]
  --join GATEWAY TOKEN  enrol with the command shown under Machines -> Add machine
  --no-join             install the binary and the unit only; join later with --join
  --version vX.Y.Z      release to install (default: latest)
  --base-url URL        download demand-agent-linux-<arch> and SHA256SUMS from URL instead
  --install-engine      where neither Docker nor Podman is: install Podman, or Docker if Podman is too old
  --install-podman      use Podman, even beside Docker; install it when it is missing
  --install-docker      use Docker; install it with https://get.docker.com when it is missing
  --uninstall           stop and remove the service and the binary
  --purge               with --uninstall, also delete /var/lib/demand-agent (enrolment and game data)
EOF
}

say() { printf '%s\n' "demand-agent: $*"; }
die() { printf '%s\n' "demand-agent: $*" >&2; exit 1; }

while [ $# -gt 0 ]; do
    case "$1" in
        --join)
            [ $# -ge 3 ] || die "--join needs the gateway and the token"
            gateway=$2 token=$3
            shift 3
            continue
            ;;
        --no-join) join=0 ;;
        --version)
            [ $# -ge 2 ] || die "--version needs a value"
            version=$2
            shift
            ;;
        --base-url)
            [ $# -ge 2 ] || die "--base-url needs a value"
            base_url=$2
            shift
            ;;
        --install-engine | --install-podman | --install-docker) install=${1#--install-} ;;
        --uninstall) uninstall=1 ;;
        --purge) purge=1 ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; die "unknown option: $1" ;;
    esac
    shift
done

has() { command -v "$1" >/dev/null 2>&1; }
has_systemd() { has systemctl && [ -d /run/systemd/system ]; }

[ "$(id -u)" = 0 ] || die "run as root, e.g. curl -fsSL ... | sudo sh -s -- --join ..."

uninstall() {
    if has_systemd && [ -f "$UNIT" ]; then
        systemctl disable --now demand-agent || true
    fi
    rm -f "$UNIT" "$BIN"
    if has_systemd; then
        systemctl daemon-reload
    fi
    if [ "$purge" = 1 ]; then
        rm -rf "$STATE"
        say "removed, with $STATE"
    else
        say "removed; $STATE keeps the enrolment and game data (add --purge to delete it)"
    fi
    say "game containers keep running; remove them with docker or podman rm -f, and the machine in the console"
}

if [ "$uninstall" = 1 ]; then
    uninstall
    exit 0
fi

if [ "$join" = 1 ] && [ -z "$token" ] && [ ! -f "$STATE/agent.json" ]; then
    usage >&2
    die "this machine is not enrolled: pass --join with the values from Machines -> Add machine"
fi

case "$(uname -m)" in
    x86_64 | amd64) arch=amd64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) die "unsupported architecture $(uname -m); builds exist for x86_64 and aarch64" ;;
esac
[ "$(uname -s)" = Linux ] || die "the agent runs on Linux only"

fetch() {
    if has curl; then
        curl -fsSL --retry 3 -o "$2" "$1"
    elif has wget; then
        wget -q -O "$2" "$1"
    else
        die "curl or wget is needed"
    fi
}

# Podman can bring a command named docker, which is not Docker.
has_docker() { has docker && ! docker --version 2>/dev/null | grep -qi podman; }
has_podman() { has podman; }
docker_answers() { has_docker && docker info >/dev/null 2>&1; }
podman_answers() { has podman && [ -S /run/podman/podman.sock ]; }

# An agent from before Podman support does not know the command and names nothing.
agent_knows() { "$BIN" runtimes 2>/dev/null | grep -qx "$1"; }

# Whether the version number $1 is at least 3.4, the oldest Podman the agent is tested with.
new_enough() { printf '%s\n' "${1#*:}" | awk -F. '{ exit !($1 > 3 || ($1 == 3 && $2 + 0 >= 4)) }'; }

start_podman() {
    new_enough "$(podman version --format '{{.Client.Version}}')" || return 1
    systemctl enable --now podman.socket >/dev/null 2>&1 || return 1
    podman_answers
}

install_podman() {
    if has apt-get; then
        apt-get update -q >/dev/null
        offered=$(apt-cache policy podman | awk '/Candidate:/ { print $2 }')
        new_enough "$offered" || return 1
        DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=300 install -yq podman
    elif has dnf; then
        dnf -y install podman
    elif has zypper; then
        zypper --non-interactive install podman
    elif has pacman; then
        pacman -Sy --noconfirm --needed podman
    else
        return 1
    fi >"$tmp/podman.log" 2>&1 || return 1
    start_podman
}

install_docker() {
    say "installing Docker with get.docker.com"
    fetch https://get.docker.com "$tmp/get-docker.sh"
    sh "$tmp/get-docker.sh"
    if has_systemd; then
        systemctl enable --now docker
    fi
    docker_answers || die "Docker was installed but does not run"
    engine=docker
}

# Whether $1 runs game servers now, which the other program would start a second time on the same files.
plays() { "has_$1" && [ -n "$("$1" ps -q --filter name=^demand- 2>/dev/null)" ]; }

# Game servers are containers: what is here is used, Docker first, and Podman is installed where neither is. A
# choice made with --install-podman stays for later upgrades: the unit remembers it.
ensure_engine() {
    playing=
    if plays docker; then playing=docker; elif plays podman; then playing=podman; fi
    case "$install" in
        podman | docker)
            [ "${playing:-$install}" = "$install" ] || die "game servers run in $playing now; stop them in the console first"
            ;;
        *)
            if [ -z "$playing" ] && grep -qs 'ENGINE=podman' "$UNIT"; then playing=podman; fi
            [ "$playing" != podman ] || install=podman
            ;;
    esac
    if has_docker && [ "$install" != podman ]; then
        docker_answers || { has_systemd && systemctl enable --now docker >/dev/null 2>&1; } || true
        docker_answers || die "Docker is installed but not running; start it and run this again"
        engine=docker
        return 0
    fi
    podman=0
    if has_systemd && agent_knows podman; then
        podman=1
    fi
    if [ "$podman" = 1 ] && [ "$install" != docker ] && has podman; then
        if start_podman; then
            engine=podman
            return 0
        fi
        [ "$install" = engine ] || die "Podman 3.4 or newer is needed and podman.socket has to run; or pass --install-docker"
    fi
    if [ -z "$install" ] && [ -t 1 ] && (: </dev/tty) 2>/dev/null; then
        # The script itself comes through a pipe, so the answer is read from the terminal.
        printf 'demand-agent: Podman or Docker is needed and missing. Install one now? [Y/n] ' >/dev/tty
        IFS= read -r answer </dev/tty || answer=n
        case "$answer" in '' | y* | Y* | д* | Д*) install=engine ;; esac
    fi
    [ -n "$install" ] || die "game servers need Podman or Docker; run this script again with --install-engine"
    if [ "$install" != docker ] && [ "$podman" = 1 ]; then
        say "installing Podman from this system's packages"
        if install_podman; then
            engine=podman
            return 0
        fi
        [ "$install" = engine ] || die "this system has no Podman 3.4 or newer; use --install-docker"
        say "this system has no Podman 3.4 or newer; taking Docker"
    fi
    [ "$install" != podman ] || die "Podman needs systemd and a newer agent; use --install-docker"
    install_docker
}

install_binary() {
    if [ -z "$base_url" ]; then
        base_url=$REPO_URL/releases/download/$version
        [ "$version" != latest ] || base_url=$REPO_URL/releases/latest/download
    fi
    asset=demand-agent-linux-$arch
    say "downloading $base_url/$asset"
    fetch "$base_url/$asset" "$tmp/$asset"
    fetch "$base_url/SHA256SUMS" "$tmp/SHA256SUMS"
    expected=$(awk -v name="$asset" '$2 == name || $2 == "*" name { print $1 }' "$tmp/SHA256SUMS")
    [ -n "$expected" ] || die "SHA256SUMS has no entry for $asset"
    actual=$(sha256sum "$tmp/$asset" | cut -d' ' -f1)
    [ "$expected" = "$actual" ] || die "checksum mismatch for $asset: expected $expected, got $actual"
    # A rename in the same directory replaces the binary even while the old one runs.
    cp "$tmp/$asset" "$BIN.new"
    chmod 755 "$BIN.new"
    mv -f "$BIN.new" "$BIN"
    say "installed $("$BIN" --version)"
}

write_unit() {
    service=docker.service
    [ "$engine" = docker ] || service=podman.socket
    cat >"$UNIT" <<EOF
[Unit]
Description=Demand agent
Documentation=$REPO_URL
After=network-online.target $service
Wants=network-online.target $service

[Service]
Environment=DEMAND_AGENT_ENGINE=$engine
ExecStart=$BIN --state-dir $STATE run --data-dir $STATE
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

install_binary
ensure_engine
mkdir -p "$STATE"
chmod 700 "$STATE"

if [ -n "$token" ]; then
    if [ -f "$STATE/agent.json" ]; then
        say "already enrolled; ignoring --join (run with --uninstall --purge to enrol again)"
    else
        "$BIN" --state-dir "$STATE" join "$gateway" "$token"
    fi
fi

if ! has_systemd; then
    say "systemd is not running here, so no service was set up" >&2
    die "start the agent with your init system: $BIN --state-dir $STATE run --data-dir $STATE"
fi

write_unit
systemctl daemon-reload
if [ -f "$STATE/agent.json" ]; then
    systemctl enable demand-agent >/dev/null 2>&1
    systemctl restart demand-agent
    say "running with $engine; see it with: systemctl status demand-agent, journalctl -u demand-agent -f"
    if [ "$engine" = podman ] && docker_answers && [ -z "$(docker ps -q)" ]; then
        say "nothing runs in Docker any more; to give its memory to the games: systemctl disable --now docker.socket docker containerd"
    fi
else
    say "installed; run this script again with --join GATEWAY TOKEN to enrol and start it"
fi
