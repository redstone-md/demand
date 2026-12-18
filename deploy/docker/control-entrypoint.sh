#!/bin/sh
# Starts the control plane as PUID:PGID. As root it first hands /data and the
# UI cache to that user, then drops privileges; started with --user it only checks.
set -eu

if [ -z "${VOLT_SECRET:-}" ]; then
    echo "VOLT_SECRET is not set; generate one with: openssl rand -base64 48" >&2
    exit 1
fi

# Without AGENT_DOWNLOAD_URL, cloud machines download the agent of this image's release.
if [ -z "${AGENT_DOWNLOAD_URL:-}" ]; then
    export AGENT_DOWNLOAD_URL="${DEMAND_AGENT_RELEASE_URL:-}"
fi

if [ "$(id -u)" = 0 ]; then
    owner="${PUID:-1000}:${PGID:-1000}"
    for dir in /data /app/.volt; do
        mkdir -p "$dir"
        [ "$(stat -c %u:%g "$dir")" = "$owner" ] || chown -R "$owner" "$dir"
    done
    exec setpriv --reuid="${PUID:-1000}" --regid="${PGID:-1000}" --clear-groups -- "$@"
fi
exec "$@"
