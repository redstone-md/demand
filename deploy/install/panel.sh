#!/bin/sh
# Installs the Demand panel with Docker Compose and Caddy, which gets a certificate for the domain.
#
#   curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh \
#     | sh -s -- --domain demand.example.com
#
# Point the domain's DNS at this host and open ports 80, 443 and 8443 first. Running it again keeps
# the secrets in .env, updates the Compose files and pulls the images.
set -eu

RAW_URL=https://raw.githubusercontent.com/redstone-md/demand
AGENT_GATEWAY=https://127.0.0.1:8443

domain=
dir=/opt/demand
ref=main
version=latest
source_url=
install_docker=0
with_agent=0
postgres=0

usage() {
    cat <<'EOF'
Usage: panel.sh --domain NAME [options]
  --domain NAME     public name of the panel; Caddy gets its certificate from Let's Encrypt
  --dir PATH        where the Compose files and .env go (default: /opt/demand)
  --postgres        use the bundled PostgreSQL instead of SQLite
  --with-agent      also install demand-agent here, to run game servers or be a bridge
  --install-docker  install Docker with https://get.docker.com when it is missing
  --version vX.Y.Z  release to run, such as a pre-release (default: latest)
  --ref REF         branch or tag of the Compose files (default: main)
  --source URL      download the files from URL instead of GitHub (a copy of deploy/)
EOF
}

say() { printf '%s\n' "demand: $*"; }
die() { printf '%s\n' "demand: $*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }

need_value() { [ "$1" -ge 2 ] || die "$2 needs a value"; }

while [ $# -gt 0 ]; do
    case "$1" in
        --domain) need_value $# "$1"; domain=$2; shift ;;
        --dir) need_value $# "$1"; dir=$2; shift ;;
        --ref) need_value $# "$1"; ref=$2; shift ;;
        --version) need_value $# "$1"; version=$2; shift ;;
        --source) need_value $# "$1"; source_url=$2; shift ;;
        --postgres) postgres=1 ;;
        --with-agent) with_agent=1 ;;
        --install-docker) install_docker=1 ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; die "unknown option: $1" ;;
    esac
    shift
done

[ -n "$domain" ] || { usage >&2; die "--domain is required"; }
# Letters, digits and inner hyphens in each dot-separated label, such as demand.example.com. The case
# also rejects a newline, which grep would read as two names.
case "$domain" in
    *[!A-Za-z0-9.-]*) die "--domain takes a host name only, such as demand.example.com" ;;
esac
printf '%s\n' "$domain" | grep -Eq '^([A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?\.)*[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?$' ||
    die "--domain takes a host name only, such as demand.example.com"
# The case also rejects a newline, which grep would read as two values.
printf '%s\n' "$version" | grep -Eq '^(latest|v[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.-]+)?)$' ||
    die "--version takes latest or a release tag such as v0.1.0"
case "$version" in
    *[!A-Za-z0-9.-]*) die "--version takes latest or a release tag such as v0.1.0" ;;
esac
# A pre-release moves neither the latest image tag nor GitHub's latest release, so it is named.
agent_version=
[ "$version" = latest ] || agent_version="--version $version"
[ "$(id -u)" = 0 ] || die "run as root, e.g. curl -fsSL ... | sudo sh -s -- --domain $domain"
[ -n "$source_url" ] || source_url=$RAW_URL/$ref/deploy

fetch() {
    if has curl; then
        curl -fsSL --retry 3 -o "$2" "$1"
    elif has wget; then
        wget -q -O "$2" "$1"
    else
        die "curl or wget is needed"
    fi
}

ensure_docker() {
    if ! has docker; then
        if [ "$install_docker" = 0 ]; then
            say "Docker is required. Install it with:" >&2
            say "  curl -fsSL https://get.docker.com | sh" >&2
            die "or run this script again with --install-docker"
        fi
        say "installing Docker with get.docker.com"
        # Runs inside $dir, after the cd below.
        fetch https://get.docker.com get-docker.sh
        sh get-docker.sh
        rm -f get-docker.sh
    fi
    if ! docker info >/dev/null 2>&1 && has systemctl; then
        systemctl enable --now docker >/dev/null 2>&1 || true
    fi
    docker info >/dev/null 2>&1 || die "Docker is installed but not running"
    docker compose version >/dev/null 2>&1 || die "the Docker Compose plugin is missing (package docker-compose-plugin)"
}

secret() {
    head -c "$1" /dev/urandom | base64 | tr -d '\n'
}

# Sets KEY=VALUE in .env, replacing the line when the key is there.
set_var() {
    if grep -q "^$1=" .env; then
        sed "s|^$1=.*|$1=$2|" .env >.env.new && mv .env.new .env
    else
        printf '%s=%s\n' "$1" "$2" >>.env
    fi
}

# Sets KEY only when it is empty, so secrets survive a second run.
set_once() {
    grep -q "^$1=." .env || set_var "$1" "$2"
}

# .env holds secrets: keep every file this script writes private to root.
umask 077
mkdir -p "$dir"
cd "$dir"
# Absolute from here on, so the messages below name the real folder.
dir=$(pwd -P)
ensure_docker

for file in compose.yaml compose.caddy.yaml compose.postgres.yaml .env.example; do
    fetch "$source_url/$file" "$file"
done

[ -f .env ] || cp .env.example .env
set_once VOLT_SECRET "$(secret 48)"
set_var DEMAND_DOMAIN "$domain"
set_var APP_URL "https://$domain"
files=compose.yaml:compose.caddy.yaml
if [ "$postgres" = 1 ] || grep -q '^COMPOSE_FILE=.*compose.postgres.yaml' .env; then
    set_once POSTGRES_PASSWORD "$(secret 24 | tr -dc 'A-Za-z0-9')"
    files=$files:compose.postgres.yaml
fi
set_var COMPOSE_FILE "$files"
# Set on every run, so a re-run with another --version, or none, moves off an earlier pin.
image_tag=${version#v}
set_var DEMAND_IMAGE "ghcr.io/redstone-md/demand:$image_tag"
set_var DEMAND_AGENT_IMAGE "ghcr.io/redstone-md/demand-agent:$image_tag"
chmod 600 .env

docker compose pull --quiet
docker compose up -d --remove-orphans

if [ "$with_agent" = 1 ]; then
    fetch "$source_url/install/agent.sh" agent.sh
    # shellcheck disable=SC2086 # agent_version is empty or two words.
    sh agent.sh --no-join $agent_version
fi

say "the panel starts at https://$domain once DNS points here; the first account is the admin"
if [ "$version" = latest ]; then
    say "files and secrets: $dir/.env; upgrade with: cd $dir && docker compose pull && docker compose up -d"
else
    say "files and secrets: $dir/.env; this install is pinned to $version: upgrade by running panel.sh again with the new --version"
fi
if [ "$with_agent" = 1 ]; then
    say "to run games here: sign up, open Machines -> Add machine and run"
    say "  sh $dir/agent.sh${agent_version:+ $agent_version} --join $AGENT_GATEWAY <token from the join command>"
fi
