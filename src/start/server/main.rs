#[cfg(unix)]
mod stop_signals;
#[cfg(windows)]
#[path = "windows_stop_signals.rs"]
mod stop_signals;

use std::process::ExitCode;
use std::sync::Arc;

use agon_modules::devices::{
    EVENTS_LONG_POLL_TIMEOUT, STANDARD_SERVER_TIMINGS, Server, ServerSettings,
    serve_app_server,
};
use agon_shared::answering::ServerError;
use agon_shared::clock::SystemClock;
use agon_start_server::{
    CommandLineError, log_listening, log_setup_code, log_startup_failure,
    parse_command_line,
};
use thiserror::Error;
use tokio::net::TcpListener;

use crate::stop_signals::StopSignals;

const PROGRAM_NAME_ARGUMENTS: usize = 1;

#[derive(Debug, Error)]
enum StartupError {
    #[error(transparent)]
    CommandLine(#[from] CommandLineError),
    #[error(transparent)]
    Server(#[from] ServerError),
    #[error("the network failed: {0}")]
    Network(#[from] std::io::Error),
}

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            log_startup_failure(&problem);
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), StartupError> {
    let arguments = std::env::args().skip(PROGRAM_NAME_ARGUMENTS);
    let command_line = parse_command_line(arguments)?;
    let settings = ServerSettings {
        data_directory: command_line.data_directory,
        public_address: command_line.public_address,
        long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
        timings: STANDARD_SERVER_TIMINGS,
    };
    let server = Arc::new(Server::open(settings, Arc::new(SystemClock))?);
    if let Some(setup_code) = server.newly_issued_setup_code() {
        log_setup_code(setup_code, &server.setup_code_path());
    }
    let listener = TcpListener::bind(&command_line.listen_address).await?;

    let stop_signals = StopSignals::listen()?;

    log_listening(&command_line.listen_address);
    let stop = stop_signals.wait_for_any();
    serve_app_server(listener, server, stop).await;
    Ok(())
}
