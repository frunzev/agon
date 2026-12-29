use std::io::{self, Write};
use std::process::ExitCode;

use orchestration_node::machine_setup::setup_joining::set_up_machine;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut keyboard = io::stdin().lock();
    let mut terminal = io::stdout().lock();
    let Err(problem) =
        set_up_machine(&arguments, &mut keyboard, &mut terminal)
    else {
        return ExitCode::SUCCESS;
    };
    let _written = writeln!(io::stderr(), "setup failed: {problem}");
    ExitCode::FAILURE
}
