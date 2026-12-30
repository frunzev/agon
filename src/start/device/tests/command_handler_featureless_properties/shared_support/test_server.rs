use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::process::{Child, ChildStderr, Command, Stdio};
use std::sync::LazyLock;

use serde_json::Value;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::free_port::pick_free_port;

const BUILD_PROGRAM: &str = env!("CARGO");
const DEVICE_FOLDER: &str = env!("CARGO_MANIFEST_DIR");
const BUILD_ARGUMENTS: [&str; 6] = [
    "build",
    "--package",
    "agon-start-server",
    "--message-format",
    "json",
    "--quiet",
];
const ADDRESS_SCHEME: &str = "http://";
const LISTENING_LINE_START: &str = "orchestration server listening on ";
const SETUP_CODE_FILE_NAME: &str = "setup-code";

static SERVER_PROGRAM: LazyLock<Result<String, String>> =
    LazyLock::new(build_server_program);

#[derive(Debug)]
pub struct TestServer {
    pub address: String,
    program: Child,
    open_log: BufReader<ChildStderr>,
    data_directory: TempDir,
}

#[derive(Debug)]
pub struct SilentServer {
    listener: TcpListener,
}

impl SilentServer {
    pub fn was_called(&self) -> bool {
        self.listener.accept().is_ok()
    }
}

impl TestServer {
    pub fn start() -> Result<Self, String> {
        let program_path = SERVER_PROGRAM.as_ref().map_err(Clone::clone)?;
        let data_directory = TempDir::new().map_err(describe)?;
        let listen_address = format!("127.0.0.1:{}", pick_free_port()?);
        let mut program = Command::new(program_path)
            .args(["--listen", &listen_address, "--data-directory"])
            .arg(data_directory.path())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(describe)?;
        let log = program.stderr.take();
        let mut server = Self {
            address: format!("{ADDRESS_SCHEME}{listen_address}"),
            program,
            open_log: BufReader::new(log.ok_or("the server has no log")?),
            data_directory,
        };
        server.wait_until_it_listens()?;
        Ok(server)
    }

    pub fn read_setup_code(&self) -> Result<String, String> {
        let code_path = self.data_directory.path().join(SETUP_CODE_FILE_NAME);
        let setup_code = fs::read_to_string(code_path).map_err(describe)?;
        Ok(setup_code.trim().to_owned())
    }

    pub fn become_silent(self) -> Result<SilentServer, String> {
        let address = self.address.clone();
        drop(self);
        let listen_address = address.trim_start_matches(ADDRESS_SCHEME);
        let listener = TcpListener::bind(listen_address).map_err(describe)?;
        listener.set_nonblocking(true).map_err(describe)?;
        Ok(SilentServer { listener })
    }

    fn wait_until_it_listens(&mut self) -> Result<(), String> {
        for line in self.open_log.by_ref().lines() {
            if line.map_err(describe)?.starts_with(LISTENING_LINE_START) {
                return Ok(());
            }
        }
        Err("the server program ended before it listened".to_owned())
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _was_running = self.program.kill();
        let _ended = self.program.wait();
    }
}

fn build_server_program() -> Result<String, String> {
    let built = Command::new(BUILD_PROGRAM)
        .args(BUILD_ARGUMENTS)
        .current_dir(DEVICE_FOLDER)
        .output()
        .map_err(describe)?;
    String::from_utf8_lossy(&built.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|message| message["executable"].as_str().map(str::to_owned))
        .ok_or_else(|| String::from_utf8_lossy(&built.stderr).into_owned())
}
