use interprocess::local_socket::{Stream, prelude::*};
use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("status") => status(),
        _ => hello(),
    }
}

/// Prints where the files live and whether a server is answering.
/// Never starts a server.
fn status() -> io::Result<()> {
    println!("state folder: {}", common::state_dir()?.display());
    match Stream::connect(common::socket_name()?) {
        Ok(conn) => {
            let mut conn = BufReader::new(conn);
            conn.get_mut().write_all(b"status\n")?;
            let mut reply = String::new();
            conn.read_line(&mut reply)?;
            print!("server: running, {reply}");
        }
        Err(_) => println!("server: not running"),
    }
    Ok(())
}

fn hello() -> io::Result<()> {
    let mut conn = BufReader::new(connect_or_spawn()?);
    conn.get_mut().write_all(b"hello\n")?;
    let mut reply = String::new();
    conn.read_line(&mut reply)?;
    print!("{reply}");
    Ok(())
}

fn connect_or_spawn() -> io::Result<Stream> {
    match Stream::connect(common::socket_name()?) {
        Ok(conn) => return Ok(conn),
        // A server is there but refuses us (for example, one running as admin).
        // Starting another one won't help.
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Err(e),
        Err(_) => {}
    }

    let exe = std::env::current_exe()?
        .with_file_name(format!("wip-wip-server{}", std::env::consts::EXE_SUFFIX));
    let mut cmd = Command::new(exe);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    common::spawn_detached(&mut cmd)?;

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match Stream::connect(common::socket_name()?) {
            Ok(conn) => return Ok(conn),
            Err(e) if Instant::now() >= deadline => return Err(e),
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}
