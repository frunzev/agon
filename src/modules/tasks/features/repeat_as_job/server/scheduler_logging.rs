use agon_shared::answering::ServerError;

pub fn log_scheduler_failure(problem: &ServerError) {
    eprintln!("scheduler could not start jobs: {problem}");
}

pub fn log_requeue_failure(problem: &ServerError) {
    eprintln!("scheduler could not requeue abandoned steps: {problem}");
}

pub fn log_outage_report_failure(problem: &ServerError) {
    eprintln!("scheduler could not report machine outages: {problem}");
}

pub fn log_file_removal_failure(problem: &ServerError) {
    eprintln!("scheduler could not remove old attached files: {problem}");
}
