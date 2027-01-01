use std::collections::BTreeMap;
use std::fs::{self, DirBuilder};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use agon_shared::processes::find_program;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;

use super::engine_calls::call_engine;
use super::public_gate::PublicGate;
use crate::agents::shared::{
    ENGINE_PROGRAM, SandboxEngine, keeps_network_closed, lends_nothing,
    list_strict_settings,
};

const GATE_SETTING: &str = "proxy.sandbox";
const NO_SIGN_IN_SETTING: &str = "feature.optional-login";
const SWITCHED_ON: &str = "true";
const LENDS_SOMETHING: &str =
    "Docker Sandboxes would lend things of this computer, so no agent starts";
const NETWORK_NOT_CLOSED: &str =
    "the reachable sites cannot be limited, so no agent starts";

const NOT_AN_OWN_DAEMON: &str = "Docker Sandboxes would share its state with \
    other programs of this computer, so no agent starts";

#[derive(Deserialize)]
struct DaemonState {
    socket: PathBuf,
}

type StartedEngines = BTreeMap<PathBuf, PublicGate>;

static STARTED_ENGINES: LazyLock<Mutex<StartedEngines>> =
    LazyLock::new(Mutex::default);

pub async fn start_engine(engine: &SandboxEngine) -> Result<(), Error> {
    let mut started_engines = STARTED_ENGINES.lock().await;
    let has_started = started_engines.contains_key(&engine.folder);
    if has_started && engine.folder.is_dir() {
        return Ok(());
    }
    find_program(ENGINE_PROGRAM, engine.find_search_path().as_ref())
        .map_err(|problem| Error::new(ErrorKind::NotFound, problem))?;
    for folder in engine.list_own_folders() {
        create_private_folder(&folder)?;
    }

    ensure_own_daemon(engine).await?;
    let gate = PublicGate::open()?;
    change_setting(engine, NO_SIGN_IN_SETTING, SWITCHED_ON).await?;
    if apply_strict_settings(engine).await.is_err() {
        restart_daemon(engine).await?;
        apply_strict_settings(engine).await?;
    }
    change_setting(engine, GATE_SETTING, &gate.address()).await?;
    restart_daemon(engine).await?;
    close_network(engine).await?;
    started_engines.insert(engine.folder.clone(), gate);
    Ok(())
}

pub async fn stop_engine(engine: &SandboxEngine) -> Result<(), Error> {
    let mut started_engines = STARTED_ENGINES.lock().await;
    if started_engines.remove(&engine.folder).is_some() {
        call_engine(&engine.describe_words(&["daemon", "stop"])).await?;
    }
    Ok(())
}

pub async fn ensure_nothing_is_lent(
    engine: &SandboxEngine,
) -> Result<(), Error> {
    let settings = read_settings(engine).await?;
    if !lends_nothing(&settings) {
        return Err(Error::other(LENDS_SOMETHING));
    }
    if !is_network_closed(engine).await? {
        return Err(Error::other(NETWORK_NOT_CLOSED));
    }
    Ok(())
}

async fn ensure_own_daemon(engine: &SandboxEngine) -> Result<(), Error> {
    let words = ["daemon", "status", "--json"];
    let printed_state = call_engine(&engine.describe_words(&words)).await?;
    let state: DaemonState = serde_json::from_str(&printed_state)?;
    if state.socket.starts_with(&engine.folder) {
        return Ok(());
    }
    Err(Error::other(NOT_AN_OWN_DAEMON))
}

async fn restart_daemon(engine: &SandboxEngine) -> Result<(), Error> {
    call_engine(&engine.describe_words(&["daemon", "stop"])).await?;
    let words = ["daemon", "start", "--detach"];
    call_engine(&engine.describe_words(&words)).await?;
    Ok(())
}

async fn change_setting(
    engine: &SandboxEngine,
    key: &str,
    value: &str,
) -> Result<(), Error> {
    let words = ["settings", "set", key, value];
    call_engine(&engine.describe_words(&words)).await?;
    Ok(())
}

async fn apply_strict_settings(engine: &SandboxEngine) -> Result<(), Error> {
    if lends_nothing(&read_settings(engine).await?) {
        return Ok(());
    }
    for (key, value) in list_strict_settings() {
        let written_value = match value {
            Value::String(text) => text,
            other => other.to_string(),
        };
        change_setting(engine, key, &written_value).await?;
    }
    Ok(())
}

async fn close_network(engine: &SandboxEngine) -> Result<(), Error> {
    if matches!(is_network_closed(engine).await, Ok(true)) {
        return Ok(());
    }
    let words = ["policy", "init", "deny-all"];
    call_engine(&engine.describe_words(&words)).await?;
    Ok(())
}

async fn is_network_closed(engine: &SandboxEngine) -> Result<bool, Error> {
    let words = ["policy", "ls", "--json"];
    let rules = call_engine(&engine.describe_words(&words)).await?;
    Ok(keeps_network_closed(&rules))
}

async fn read_settings(engine: &SandboxEngine) -> Result<String, Error> {
    let words = ["settings", "ls", "--json"];
    call_engine(&engine.describe_words(&words)).await
}

#[cfg(unix)]
fn create_private_folder(folder: &Path) -> Result<(), Error> {
    use std::fs::Permissions;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

    const OWNER_ONLY: u32 = 0o700;
    DirBuilder::new()
        .recursive(true)
        .mode(OWNER_ONLY)
        .create(folder)?;
    fs::set_permissions(folder, Permissions::from_mode(OWNER_ONLY))
}

#[cfg(not(unix))]
fn create_private_folder(folder: &Path) -> Result<(), Error> {
    fs::create_dir_all(folder)
}
