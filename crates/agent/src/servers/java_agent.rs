//! Java agents: a checked jar kept beside the servers' data and mounted read-only into their containers.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail, ensure};
use demand_protocol::v1::JavaAgent;

use super::fetch;

const FOLDER: &str = "java-agents";
const MOUNTED: &str = "/opt/demand/java-agent.jar";
/// Every JVM reads it, so it works whatever the egg's start command is.
const OPTIONS: &str = "JAVA_TOOL_OPTIONS";
const MAX_BYTES: u64 = 16 << 20;

/// A Java agent whose jar is on this machine.
#[derive(Debug)]
pub struct Prepared {
    jar: PathBuf,
    options: String,
}

/// Downloads the jar of `agent` below `root` unless it is there.
pub async fn prepare(root: &Path, agent: Option<&JavaAgent>) -> Result<Option<Prepared>> {
    let Some(agent) = agent else { return Ok(None) };
    let options = options(agent)?;
    let file = agent.file.as_ref().context("the Java agent has no file")?;
    fetch::check(file).map_err(|error| anyhow!(error))?;
    let digest = if file.sha512.is_empty() { &file.sha1 } else { &file.sha512 };
    // `check` made sure the digest is hex, so it is a plain file name.
    let jar = root.join(FOLDER).join(format!("{}.jar", digest[..32].to_ascii_lowercase()));
    if !jar.exists() {
        tokio::fs::create_dir_all(root.join(FOLDER)).await.context("cannot create the folder of Java agents")?;
        // Two servers may start at once, so each writes its own file.
        let partial = jar.with_extension(format!("{:016x}.part", rand::random::<u64>()));
        let into = std::fs::File::create(&partial).context("cannot write the Java agent")?;
        let saved = fetch::save(file, into, MAX_BYTES).await;
        if let Err(error) = saved {
            let _ = tokio::fs::remove_file(&partial).await;
            bail!("cannot download the Java agent this server needs: {error}");
        }
        tokio::fs::rename(&partial, &jar).await.context("cannot keep the Java agent")?;
    }
    Ok(Some(Prepared { jar, options }))
}

/// The JVM's own option for the agent and those that go with it. The JVM splits the variable at spaces.
fn options(agent: &JavaAgent) -> Result<String> {
    let plain = |text: &str| !text.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '\'');
    ensure!(
        plain(&agent.argument) && agent.options.iter().all(|option| plain(option) && option.starts_with("-D")),
        "the Java agent has options this machine does not accept"
    );
    let loaded = format!("-javaagent:{MOUNTED}={}", agent.argument);
    Ok(std::iter::once(loaded).chain(agent.options.iter().cloned()).collect::<Vec<_>>().join(" "))
}

impl Prepared {
    /// The mount that brings the jar into the container.
    pub fn bind(&self) -> String {
        format!("{}:{MOUNTED}:ro", self.jar.display())
    }

    /// Adds the options to the container's environment, after any the server sets itself.
    pub fn add_to(&self, env: &mut Vec<String>) {
        let name = format!("{OPTIONS}=");
        let own = env.iter().find_map(|entry| entry.strip_prefix(&name)).unwrap_or_default().to_owned();
        env.retain(|entry| !entry.starts_with(&name));
        env.push(format!("{name}{}", format!("{own} {}", self.options).trim_start()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_joins_the_options_a_server_has_and_none_can_be_smuggled_in() {
        let agent = JavaAgent {
            argument: "https://demand.example/api/yggdrasil".into(),
            options: vec!["-Dauthlibinjector.noLogFile".into()],
            ..JavaAgent::default()
        };
        let prepared = Prepared { jar: "/srv/a.jar".into(), options: options(&agent).unwrap() };
        let mut env = vec!["A=1".to_owned(), "JAVA_TOOL_OPTIONS=-Xss2M".to_owned()];
        prepared.add_to(&mut env);
        let expected = "JAVA_TOOL_OPTIONS=-Xss2M -javaagent:/opt/demand/java-agent.jar=https://demand.example/api/yggdrasil \
                        -Dauthlibinjector.noLogFile";
        assert_eq!(env, ["A=1", expected]);
        for (argument, option) in [("a -Xrunx", "-Da=b"), ("a", "-XX:OnOutOfMemoryError=sh"), ("a", "-Da=b\t-Xrunx")] {
            let agent = JavaAgent { argument: argument.into(), options: vec![option.into()], ..JavaAgent::default() };
            assert!(options(&agent).is_err(), "{argument} {option}");
        }
    }
}
