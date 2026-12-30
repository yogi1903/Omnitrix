//! Opt-in compatibility check. No client tools, credentials, prompts or session creation.
use acp::{schema::ProtocolVersion, v1::schema::*};
use agent_client_protocol as acp;
use async_process::{Command, Stdio};
use std::{env, error::Error, path::Path, time::Duration};

fn isolated_command(exe: &Path, profile: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.current_dir(profile).env_clear();
    for key in ["SystemRoot", "WINDIR", "LANG", "LC_ALL"] {
        if let Some(value) = env::var_os(key) {
            cmd.env(key, value);
        }
    }
    for key in [
        "HOME",
        "USERPROFILE",
        "HERMES_HOME",
        "APPDATA",
        "LOCALAPPDATA",
        "TMP",
        "TEMP",
        "TMPDIR",
    ] {
        cmd.env(key, profile);
    }
    cmd.env("PYTHONUTF8", "1")
        .env("PYTHONNOUSERSITE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    cmd
}

fn check(info: &InitializeResponse) -> Result<(), &'static str> {
    if info.protocol_version != ProtocolVersion::V1 {
        return Err("unsupported ACP version");
    }
    if !matches!(&info.agent_info, Some(agent) if agent.name == "hermes-agent") {
        return Err("expected hermes-agent");
    }
    Ok(())
}

async fn probe(exe: &Path) -> Result<(), Box<dyn Error>> {
    let profile = tempfile::Builder::new().prefix("omni-probe-").tempdir()?;
    let mut child = isolated_command(exe, profile.path()).spawn()?;
    let transport =
        acp::ByteStreams::new(child.stdin.take().unwrap(), child.stdout.take().unwrap());
    let handshake = acp::Client
        .v1()
        .connect_with(transport, async |connection| {
            connection
                .send_request(InitializeRequest::new(ProtocolVersion::V1))
                .block_task()
                .await
        });
    let response =
        futures_lite::future::or(async { Ok::<_, Box<dyn Error>>(handshake.await?) }, async {
            async_io::Timer::after(Duration::from_secs(45)).await;
            Err("Hermes initialization timed out".into())
        })
        .await;
    // Closing stdin normally ends ACP. Bound the wait even if the agent ignores EOF.
    if futures_lite::future::or(async { child.status().await.map(Some) }, async {
        async_io::Timer::after(Duration::from_secs(2)).await;
        Ok(None)
    })
    .await?
    .is_none()
    {
        child.kill()?;
        child.status().await?;
    }
    let response = response?;
    check(&response)?;
    println!(
        "Hermes {} • ACP v1 • load session = {} • images = {} • embedded context = {}",
        response.agent_info.unwrap().version.escape_default(),
        response.agent_capabilities.load_session,
        response.agent_capabilities.prompt_capabilities.image,
        response
            .agent_capabilities
            .prompt_capabilities
            .embedded_context
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [command, path] = args.as_slice() else {
        return Err("Usage: omni-harness probe-hermes <absolute path to hermes-acp>".into());
    };
    let exe = Path::new(path);
    if command != "probe-hermes" || !exe.is_absolute() || !exe.is_file() {
        return Err("Expected probe-hermes and an absolute executable path".into());
    }
    async_io::block_on(probe(exe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_hermes_identity() {
        let mut response = InitializeResponse::new(ProtocolVersion::V1);
        assert!(check(&response).is_err());
        response.agent_info = Some(Implementation::new("other", "1"));
        assert!(check(&response).is_err());
        response.agent_info = Some(Implementation::new("hermes-agent", "1"));
        assert!(check(&response).is_ok());
    }
}
