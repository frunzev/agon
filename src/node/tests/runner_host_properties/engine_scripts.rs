use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use orchestration_node::runner_bridge::{
    ImageProbeOutcome, probe_local_image,
};

use crate::support::test_device::describe;

pub const ENGINE_FILE_NAME: &str = "engine";
pub const INFO_CALL: &str = "info";
pub const IMAGE_CALL: &str = "image";
pub const PROBE_LIMIT: Duration = Duration::from_secs(30);
const EXECUTABLE_MODE: u32 = 0o755;
const CALLS_SUFFIX: &str = ".calls";
const IMAGE_SUFFIX: &str = ".image";
const HELD_SUFFIX: &str = ".held-";
const RECORD_CALL: &str = "printf '%s\\n' \"$1\" >> \"$0.calls\"\n";
const WAIT_WHILE_HELD: &str = "looks=0\n\
     while [ -f \"$0.held-$1\" ] && [ $looks -lt 100 ]; do\n\
     sleep 0.1\n\
     looks=$((looks + 1))\n\
     done\n";
const RECORD_IMAGE: &str = "printf '%s' \"$3\" > \"$0.image\"\n";
const READ_ALL_INPUT: &str = "cat > /dev/null\n";
const REMOVE_ENGINE: &str = "rm \"$0\"\n";
const WRITE_LOUDLY: &str = "head -c 2000000 /dev/zero\n\
     head -c 2000000 /dev/zero >&2\n";

#[derive(Clone, Copy, Debug)]
pub struct EngineAnswers {
    pub info_exit_code: u8,
    pub image_exit_code: u8,
}

#[derive(Clone, Copy, Debug)]
pub enum EngineManner {
    Plain,
    ReadsInput,
    WritesLoudly,
    RemovesItself,
}

fn describe_manner(manner: EngineManner) -> &'static str {
    match manner {
        EngineManner::Plain => "",
        EngineManner::ReadsInput => READ_ALL_INPUT,
        EngineManner::WritesLoudly => WRITE_LOUDLY,
        EngineManner::RemovesItself => REMOVE_ENGINE,
    }
}

fn build_engine_script(
    answers: EngineAnswers,
    manner: EngineManner,
) -> String {
    let manner_lines = describe_manner(manner);
    let info_exit_code = answers.info_exit_code;
    let image_exit_code = answers.image_exit_code;
    format!(
        "#!/bin/sh\n{RECORD_CALL}{WAIT_WHILE_HELD}{manner_lines}\
         if [ \"$1\" = info ]; then exit {info_exit_code}; fi\n\
         {RECORD_IMAGE}exit {image_exit_code}\n"
    )
}

pub fn write_engine(
    folder: &Path,
    answers: EngineAnswers,
    manner: EngineManner,
) -> Result<PathBuf, String> {
    let engine_path = folder.join(ENGINE_FILE_NAME);
    let script = build_engine_script(answers, manner);
    fs::write(&engine_path, script).map_err(describe)?;
    let permissions = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(&engine_path, permissions).map_err(describe)?;
    Ok(engine_path)
}

fn with_suffix(engine_path: &Path, suffix: &str) -> PathBuf {
    let mut suffixed = engine_path.as_os_str().to_owned();
    suffixed.push(suffix);
    PathBuf::from(suffixed)
}

pub fn hold_call(engine_path: &Path, call: &str) -> Result<(), String> {
    fs::write(locate_hold(engine_path, call), "").map_err(describe)
}

pub fn release_call(engine_path: &Path, call: &str) -> Result<(), String> {
    fs::remove_file(locate_hold(engine_path, call)).map_err(describe)
}

fn locate_hold(engine_path: &Path, call: &str) -> PathBuf {
    with_suffix(engine_path, &format!("{HELD_SUFFIX}{call}"))
}

pub fn read_calls(engine_path: &Path) -> Vec<String> {
    let calls_path = with_suffix(engine_path, CALLS_SUFFIX);
    let calls_text = fs::read_to_string(calls_path).unwrap_or_default();
    let mut calls = Vec::new();
    for call in calls_text.lines() {
        calls.push(call.to_owned());
    }
    calls
}

pub fn read_probed_image(engine_path: &Path) -> Option<String> {
    fs::read_to_string(with_suffix(engine_path, IMAGE_SUFFIX)).ok()
}

fn probe_and_report(
    engine_program: &str,
    image: &str,
    sender: &mpsc::Sender<ImageProbeOutcome>,
) {
    let outcome = probe_local_image(engine_program, image);
    let _receiver_gone = sender.send(outcome);
}

pub fn probe_within_limit(
    engine_program: &str,
    image: &str,
) -> Result<ImageProbeOutcome, String> {
    let (sender, receiver) = mpsc::channel();
    let program = engine_program.to_owned();
    let probed_image = image.to_owned();
    thread::spawn(move || probe_and_report(&program, &probed_image, &sender));
    receiver.recv_timeout(PROBE_LIMIT).map_err(describe)
}
