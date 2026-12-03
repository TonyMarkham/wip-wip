use interprocess::{
    local_socket::{GenericNamespaced, Listener, ListenerOptions, Name, ToNsName},
    os::windows::{local_socket::ListenerOptionsExt as _, security_descriptor::SecurityDescriptor},
};
use std::{io, os::windows::process::CommandExt, path::PathBuf, process::Command};

const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
const LOCAL_APP_DATA: &str = "LOCALAPPDATA";
const GLOBAL_SERVER_DIRECTORY: &str = "wip-wip";
const USERNAME: &str = "USERNAME";

/// %LOCALAPPDATA%\wip-wip, which holds the lock file.
pub fn state_dir() -> io::Result<PathBuf> {
    let base = std::env::var_os(LOCAL_APP_DATA).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("{LOCAL_APP_DATA} is not set"),
        )
    })?;
    let dir = PathBuf::from(base).join("wip-wip");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// \\.\pipe\wip-wip-<user>. Pipe names are shared by the whole machine,
/// so the user name keeps each user's server separate.
pub fn socket_name() -> io::Result<Name<'static>> {
    let user = std::env::var(USERNAME)
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, format!("{USERNAME} is not set")))?;
    format!("{GLOBAL_SERVER_DIRECTORY}-{user}").to_ns_name::<GenericNamespaced>()
}

/// Only SYSTEM and the pipe's owner (you) may connect.
pub fn bind_listener() -> io::Result<Listener> {
    let sddl = widestring::U16CString::from_str("D:P(A;;GA;;;SY)(A;;GA;;;OW)")
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    ListenerOptions::new()
        .name(socket_name()?)
        .security_descriptor(SecurityDescriptor::deserialize(&sddl)?)
        .create_sync()
}

/// Starts `cmd` with no console window and, where allowed, outside the
/// terminal's job, so closing the terminal doesn't take the server down.
pub fn spawn_detached(cmd: &mut Command) -> io::Result<()> {
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB);
    match cmd.spawn() {
        Ok(_) => Ok(()),
        // The terminal's job forbids breakaway. Start the server inside it;
        // it then dies with the terminal. (herdr starts it through WMI here.)
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
            cmd.spawn().map(|_| ())
        }
        Err(e) => Err(e),
    }
}
