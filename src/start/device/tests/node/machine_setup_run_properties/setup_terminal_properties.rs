use std::io::{self, ErrorKind, Write};
use std::thread;

use agon_start_device::machine_setup::setup_joining::{
    MachineSetupProblem, set_up_machine,
};
use proptest::prelude::*;

use crate::machine_setup_run_properties::setup_request::{
    DrawnMachine, machine_strategy, request_setup, wait_for_approver_words,
};
use crate::support::property_failure::fail;

const TERMINAL_CASES: u32 = 2;
const LINES_BEFORE_THE_END: usize = 3;
const LINE_END: u8 = b'\n';
const TYPED_YES: &[u8] = b"yes\n";

#[derive(Debug)]
struct ClosingTerminal {
    lines_left: usize,
}

impl ClosingTerminal {
    fn refuse_when_closed(&self) -> io::Result<()> {
        if self.lines_left == 0 {
            return Err(io::Error::from(ErrorKind::BrokenPipe));
        }
        Ok(())
    }
}

impl Write for ClosingTerminal {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        self.refuse_when_closed()?;
        if text.contains(&LINE_END) {
            self.lines_left -= 1;
        }
        Ok(text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.refuse_when_closed()
    }
}

fn check_closing_after(
    machine: &DrawnMachine,
    lines_left: usize,
) -> Result<(), TestCaseError> {
    let requested = request_setup(machine).map_err(fail)?;
    let arguments = requested.arguments;
    let code = &requested.session["code"];
    let mut keyboard = TYPED_YES;
    let mut terminal = ClosingTerminal { lines_left };

    let setting_up = thread::spawn(move || {
        set_up_machine(&arguments, &mut keyboard, &mut terminal)
    });
    wait_for_approver_words(&requested.desk, code).map_err(fail)?;
    let ended = setting_up.join().map_err(|_| fail("the setup panicked"))?;

    let is_terminal_problem =
        matches!(ended, Err(MachineSetupProblem::Terminal(_)));
    prop_assert!(is_terminal_problem, "{:?}", ended);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TERMINAL_CASES))]

    #[test]
    fn test_show_words_property_a_closed_terminal_ends_the_setup(
        machine in machine_strategy(),
    ) {
        for lines_left in 0..LINES_BEFORE_THE_END {
            check_closing_after(&machine, lines_left)?;
        }
    }
}
