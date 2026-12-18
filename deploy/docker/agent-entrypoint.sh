#!/bin/sh
# Enrols on first start when DEMAND_GATEWAY and DEMAND_JOIN_TOKEN are set, then runs the agent.
# Other arguments go to demand-agent unchanged, e.g. `join <gateway> <token>`.
set -eu

state="${DEMAND_AGENT_STATE:-/var/lib/demand-agent}"
mkdir -p "$state" "${DEMAND_AGENT_DATA:-$state}"

if [ "${1:-}" = run ] && [ ! -f "$state/agent.json" ]; then
    if [ -z "${DEMAND_GATEWAY:-}" ] || [ -z "${DEMAND_JOIN_TOKEN:-}" ]; then
        echo "not enrolled: set DEMAND_GATEWAY and DEMAND_JOIN_TOKEN from Machines -> Add machine" >&2
        exit 1
    fi
    demand-agent join "$DEMAND_GATEWAY" "$DEMAND_JOIN_TOKEN"
fi
exec demand-agent "$@"
