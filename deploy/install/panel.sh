#!/bin/sh
# Installs Demand with Docker Compose. In a terminal it asks a few questions; Enter accepts the answer in
# brackets. Without a terminal, or with --yes, it takes everything from the flags.
#
#   curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh | sudo sh
#   ... | sudo sh -s -- --yes --domain demand.example.com --with-agent
#
# Running it again updates Demand and keeps every setting and secret in .env.
# This file reads the flags and downloads the rest: panel/{ask,checks,docker,setup}.sh.
# shellcheck disable=SC2034 # The other parts read the flags.
set -eu

RAW_URL=https://raw.githubusercontent.com/redstone-md/demand
DOCS_URL=https://github.com/redstone-md/demand/blob/main/docs/deployment.md

lang=
domain=
lan=0
dir=/opt/demand
ref=main
version=latest
source_url=
install_docker=0
games=
postgres=0
unattended=0
pull=1

usage() {
    cat <<'EOF'
Usage: panel.sh [options]
  --domain NAME     public name of the panel; Caddy gets its certificate from Let's Encrypt
  --lan             no domain: open the panel by this machine's address, http://ADDRESS:8080
  --with-agent      run games on this machine too
  --no-agent        only the panel here; games run on other machines
  --yes             ask nothing; needs --domain or --lan the first time
  --lang en|ru      language of the questions
  --dir PATH        where the Compose files and .env go (default: /opt/demand)
  --postgres        use the bundled PostgreSQL instead of SQLite
  --install-docker  install Docker without asking when it is missing
  --version vX.Y.Z  release to run, such as a pre-release (default: latest)
  --no-pull         use the images this machine already has
  --ref REF         branch or tag of the Compose files (default: main)
  --source URL      download the files from URL instead of GitHub (a copy of deploy/)
EOF
}

say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "demand: $*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }
need_value() { [ "$1" -ge 2 ] || die "$2 needs a value"; }

while [ $# -gt 0 ]; do
    case "$1" in
        --domain) need_value $# "$1"; domain=$2; shift ;;
        --lan) lan=1 ;;
        --lang) need_value $# "$1"; lang=$2; shift ;;
        --dir) need_value $# "$1"; dir=$2; shift ;;
        --ref) need_value $# "$1"; ref=$2; shift ;;
        --version) need_value $# "$1"; version=$2; shift ;;
        --source) need_value $# "$1"; source_url=$2; shift ;;
        --postgres) postgres=1 ;;
        --with-agent) games=1 ;;
        --no-agent) games=0 ;;
        --install-docker) install_docker=1 ;;
        --no-pull) pull=0 ;;
        -y | --yes) unattended=1 ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; die "unknown option: $1" ;;
    esac
    shift
done

# Letters, digits and inner hyphens in each dot-separated label, such as demand.example.com. The case
# also rejects a newline, which grep would read as two names.
valid_domain() {
    case "$1" in
        '' | *[!A-Za-z0-9.-]*) return 1 ;;
    esac
    printf '%s\n' "$1" | grep -Eq '^([A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?\.)*[A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?$'
}
[ -z "$domain" ] || valid_domain "$domain" || die "--domain takes a host name only, such as demand.example.com"
[ -z "$domain" ] || [ "$lan" = 0 ] || die "--domain and --lan exclude each other"
case "$lang" in
    '' | en | ru) ;;
    *) die "--lang takes en or ru" ;;
esac
case "$version" in
    *[!A-Za-z0-9.-]*) die "--version takes latest or a release tag such as v0.1.0" ;;
esac
printf '%s\n' "$version" | grep -Eq '^(latest|v[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.-]+)?)$' ||
    die "--version takes latest or a release tag such as v0.1.0"

[ "$(uname -s)" = Linux ] || die "this script is for Linux. On Windows and macOS use Docker Desktop: $DOCS_URL"
[ "$(id -u)" = 0 ] || die "please run it with sudo: curl -fsSL $RAW_URL/main/deploy/install/panel.sh | sudo sh"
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

parts=$(mktemp -d)
trap 'rm -rf "$parts"' EXIT
trap 'exit 130' INT TERM
for part in ask checks docker setup; do
    fetch "$source_url/install/panel/$part.sh" "$parts/$part.sh" || die "could not download $source_url/install/panel/$part.sh"
    # shellcheck source=/dev/null
    . "$parts/$part.sh"
done

mkdir -p "$dir"
cd "$dir"
# Absolute from here on, so the messages name the real folder.
dir=$(pwd -P)

start_asking
read_settings
ask_settings
check_machine
ensure_docker
check_ports
[ -z "$domain" ] || check_domain
write_settings
start_panel
[ "$games" = 0 ] || start_games
finish
