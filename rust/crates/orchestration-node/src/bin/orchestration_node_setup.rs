use std::io::{self, Write};
use std::process::ExitCode;

use orchestration_node::machine_setup::setup_joining::set_up_machine;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut standard_output = io::stdout().lock();
    let Err(problem) = set_up_machine(&arguments, &mut standard_output) else {
        return ExitCode::SUCCESS;
    };
    let _written = writeln!(io::stderr(), "setup failed: {problem}");
    ExitCode::FAILURE
}
