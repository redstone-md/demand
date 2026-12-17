//! The script a new cloud machine runs once at first boot: it installs Docker and the agent, enrols the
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
if ! command -v docker >/dev/null 2>&1; then
  curl -fsSL https://get.docker.com -o /tmp/get-docker.sh
  sh /tmp/get-docker.sh
fi
curl -fsSL {download} -o /usr/local/bin/demand-agent
chmod 755 /usr/local/bin/demand-agent
mkdir -p /var/lib/demand-agent
demand-agent --state-dir /var/lib/demand-agent join {join}
cat > /etc/systemd/system/demand-agent.service <<'UNIT'
[Unit]
Description=Demand agent
After=network-online.target docker.service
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
        assert!(script.starts_with("#!/bin/sh\n"));
        let hostile = first_boot("https://x/$(reboot)/{arch}", "https://gw;reboot t");
        assert!(hostile.contains("'https://x/$(reboot)/'") && hostile.contains("join 'https://gw;reboot' 't'"));
    }
}
