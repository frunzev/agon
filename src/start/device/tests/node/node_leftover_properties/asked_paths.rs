use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

pub fn record_request_lines(listener: TcpListener) -> Receiver<String> {
    let (line_sender, request_lines) = channel();
    thread::spawn(move || drop_after_first_line(&listener, &line_sender));
    request_lines
}

fn drop_after_first_line(
    listener: &TcpListener,
    line_sender: &Sender<String>,
) {
    for connection in listener.incoming().flatten() {
        let mut request = BufReader::new(connection);
        let mut request_line = String::new();
        let is_read = request.read_line(&mut request_line).is_ok();
        if is_read && line_sender.send(request_line).is_err() {
            return;
        }
    }
}
