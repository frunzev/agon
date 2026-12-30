use std::error::Error;

use crate::support::restricted_rerun::rerun_restricted;

pub const SANDBOX_PROGRAM: &str = "/usr/bin/sandbox-exec";
const DENY_POWER_CONTROL: &str = "(version 1)(allow default)\
    (deny process-exec (literal \"/usr/bin/caffeinate\"))";

pub fn rerun_without_power_control(
    test_name: &str,
) -> Result<(), Box<dyn Error>> {
    let launcher_arguments = ["-p", DENY_POWER_CONTROL];
    rerun_restricted(SANDBOX_PROGRAM, &launcher_arguments, test_name)
}
