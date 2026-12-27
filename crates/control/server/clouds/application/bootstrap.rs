//! The script a new cloud machine runs once at first boot: it installs the agent and Podman, enrols the
//! agent with a one-time token and leaves it running as a systemd service.

/// `{arch}` in the download URL becomes `amd64` or `arm64`.
const ARCH_PLACEHOLDER: &str = "{arch}";

/// `download_url` serves the static agent binary; `join` is the gateway URL and the token, which become the
/// two arguments of `demand-agent join`. Every value is quoted, so configuration cannot run commands.
pub fn first_boot(download_url: &str, join: &str) -> String {
    let download = download_url.split(ARCH_PLACEHOLDER).map(quote).collect::<Vec<_>>().join("\"$arch\"");
    let join = join.split_whitespace().map(quote).collect::<Vec<_>>().join(" ");
    format!(
        r#"#!/bin/sh
# Written by Demand: installs the agent and enrols this machine once.
set -eu
case "$(uname -m)" in
  x86_64) arch=amd64 ;;
  aarch64) arch=arm64 ;;
  *) echo "unsupported architecture" >&2; exit 1 ;;
esac
curl -fsSL {download} -o /usr/local/bin/demand-agent
chmod 755 /usr/local/bin/demand-agent
# Podman takes less memory than Docker's daemons. Docker is for an older agent and where Podman is
# missing or older than 3.4.
podman_ready() {{
  demand-agent runtimes 2>/dev/null | grep -qx podman || return 1
  if ! command -v podman >/dev/null 2>&1; then
    apt-get -o DPkg::Lock::Timeout=300 update -q || return 1
    DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=300 install -yq podman || return 1
  fi
  podman version --format '{{{{.Client.Version}}}}' | awk -F. '{{ exit !($1 > 3 || ($1 == 3 && $2 + 0 >= 4)) }}' || return 1
  systemctl enable --now podman.socket || return 1
  curl -fsS --unix-socket /run/podman/podman.sock http://podman/_ping >/dev/null
}}
if ! command -v docker >/dev/null 2>&1 && ! podman_ready; then
  curl -fsSL https://get.docker.com -o /tmp/get-docker.sh
  sh /tmp/get-docker.sh
fi
mkdir -p /var/lib/demand-agent
demand-agent --state-dir /var/lib/demand-agent join {join}
cat > /etc/systemd/system/demand-agent.service <<'UNIT'
[Unit]
Description=Demand agent
After=network-online.target docker.service podman.socket
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/demand-agent --state-dir /var/lib/demand-agent run --data-dir /var/lib/demand-agent
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
UNIT
systemctl daemon-reload
systemctl enable --now demand-agent
"#
    )
}

/// `value` as one single-quoted shell word.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_downloads_the_agent_for_its_architecture_and_joins() {
        let script = first_boot("https://demand.example/downloads/demand-agent-linux-{arch}", "https://gw:8443 dmd1_x");
        assert!(script.contains(r#"curl -fsSL 'https://demand.example/downloads/demand-agent-linux-'"$arch"'' "#));
        assert!(script.contains("join 'https://gw:8443' 'dmd1_x'\n"));
        assert!(
            script.starts_with("#!/bin/sh\n") && script.contains("--format '{{.Client.Version}}' | awk -F. '{ exit")
        );
        let hostile = first_boot("https://x/$(reboot)/{arch}", "https://gw;reboot t");
        assert!(hostile.contains("'https://x/$(reboot)/'") && hostile.contains("join 'https://gw;reboot' 't'"));
    }
}
