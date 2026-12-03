use interprocess::local_socket::{Stream, prelude::*};
use std::{
    fs::OpenOptions,
    io::{self, BufRead, BufReader, Write},
};

const LOCK_FILE_NAME: &str = "server.lock";

fn main() -> io::Result<()> {
    // Held for the server's whole life. The OS drops it if the process dies
    // (LockFileEx on Windows, flock on Unix), so a crash never leaves it stuck.
    // Not truncating: another process may hold this file locked.
    let lock = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(common::state_dir()?.join(LOCK_FILE_NAME))?;
    if lock.try_lock().is_err() {
        return Ok(()); // another server already owns this user's socket
    }

    let listener = common::bind_listener()?;
    for conn in listener.incoming() {
        match conn {
            Ok(conn) => {
                std::thread::spawn(move || handle(conn));
            }
            Err(e) => eprintln!("accept failed: {e}"),
        }
    }
    drop(lock);
    Ok(())
}

/// Echoes each line back, tagged with the server's process ID.
fn handle(conn: Stream) {
    let mut conn = BufReader::new(conn);
    let mut line = String::new();
    while matches!(conn.read_line(&mut line), Ok(n) if n > 0) {
        let reply = format!("server pid {} got: {line}", std::process::id());
        if conn.get_mut().write_all(reply.as_bytes()).is_err() {
            break;
        }
        line.clear();
    }
}
