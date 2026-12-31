use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Display;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use agon_modules::agents::{
    ContainerEngine, ContainerSettings, describe_gate_start,
};
use proptest::prelude::TestCaseError;
use tempfile::NamedTempFile;

const OUTSIDE_WORLD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../modules/agents/tests/device/fixtures/container_engine/outside_world.js"
);
const GATE_IMAGE: &str = "agents/runner";
const GATE_PROGRAM: &str = "node";
const ANSWER_LIMIT: Duration = Duration::from_secs(20);

pub type AddressesByName = BTreeMap<String, Vec<String>>;

pub struct GateProcess {
    program: Child,
    address: SocketAddr,
    visits: NamedTempFile,
}

impl GateProcess {
    pub fn start(
        allowed_hosts: &[String],
        addresses_by_name: &AddressesByName,
    ) -> Result<Self, Box<dyn Error>> {
        let visits = NamedTempFile::new()?;
        let mut program = Command::new(GATE_PROGRAM)
            .args(list_program_arguments(allowed_hosts))
            .env("NODE_OPTIONS", format!("--require={OUTSIDE_WORLD}"))
            .env("OUTSIDE_NAMES", serde_json::to_string(addresses_by_name)?)
            .env("OUTSIDE_VISITS", visits.path())
            .stdout(Stdio::piped())
            .spawn()?;
        let printed = program.stdout.take().ok_or("the gate has no output")?;
        let mut address = String::new();
        BufReader::new(printed).read_line(&mut address)?;
        Ok(Self {
            program,
            address: address.trim().parse()?,
            visits,
        })
    }

    pub fn exchange(&self, sent: &[u8]) -> io::Result<Vec<u8>> {
        let mut client = TcpStream::connect(self.address)?;
        client.set_read_timeout(Some(ANSWER_LIMIT))?;
        client.write_all(sent)?;
        client.shutdown(Shutdown::Write)?;
        let mut answer = Vec::new();
        client.read_to_end(&mut answer)?;
        Ok(answer)
    }

    pub fn list_visits(&self) -> io::Result<Vec<String>> {
        let visits = fs::read_to_string(self.visits.path())?;
        Ok(visits.lines().map(str::to_owned).collect())
    }
}

impl Drop for GateProcess {
    fn drop(&mut self) {
        let _kill_outcome = self.program.kill();
        let _exit = self.program.wait();
    }
}

fn list_program_arguments(allowed_hosts: &[String]) -> Vec<String> {
    let container = ContainerSettings {
        engine: ContainerEngine::Docker,
        image: GATE_IMAGE.to_owned(),
        login: None,
    };
    let start = describe_gate_start(&container, "run-network", allowed_hosts);
    let mut after_options = start
        .arguments
        .into_iter()
        .skip_while(|argument| argument != GATE_IMAGE);
    after_options.next();
    after_options.collect()
}

pub fn to_case_error(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}
