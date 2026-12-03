use interprocess::local_socket::{GenericFilePath, Listener, ListenerOptions, Name, ToFsName};
use std::{
    fs::{DirBuilder, Permissions},
    io,
    os::unix::{
        fs::{DirBuilderExt as _, PermissionsExt as _},
        process::CommandExt as _,
    },
    path::PathBuf,
    process::Command,
};

const APP_DIRECTORY: &str = "wip-wip";
const SOCKET_FILE_NAME: &str = "server.sock";
const XDG_RUNTIME_DIR: &str = "XDG_RUNTIME_DIR";
const HOME: &str = "HOME";

/// $XDG_RUNTIME_DIR/wip-wip, or ~/.local/state/wip-wip if that isn't set.
/// Holds the lock file and the socket. Only you can enter it (mode 0700).
pub fn state_dir() -> io::Result<PathBuf> {
    let base = match (std::env::var_os(XDG_RUNTIME_DIR), std::env::var_os(HOME)) {
        (Some(runtime), _) => PathBuf::from(runtime),
        (None, Some(home)) => PathBuf::from(home).join(".local").join("state"),
        (None, None) => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("neither {XDG_RUNTIME_DIR} nor {HOME} is set"),
            ));
        }
    };
    let dir = base.join(APP_DIRECTORY);
    DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    // mode() is reduced by the umask and only applies when the folder is new,
    // so set the permissions again explicitly.
    std::fs::set_permissions(&dir, Permissions::from_mode(0o700))?;
    Ok(dir)
}

/// <state_dir>/server.sock. It's a file in your own private folder, so
/// unlike the Windows pipe it needs no user name to keep users apart.
pub fn socket_name() -> io::Result<Name<'static>> {
    state_dir()?
        .join(SOCKET_FILE_NAME)
        .to_fs_name::<GenericFilePath>()
}

/// Folder permissions do the job of the Windows access rule: other
/// users can't reach a socket inside a 0700 folder.
pub fn bind_listener() -> io::Result<Listener> {
    ListenerOptions::new()
        .name(socket_name()?)
        // A crashed server leaves its socket file behind, and binding to it
        // fails with AddrInUse. Deleting it is safe here: the server only
        // gets this far once it holds the lock, which proves no other server is alive.
        .try_overwrite(true)
        .create_sync()
}

/// Starts `cmd` in a new session, so closing the terminal (which sends
/// SIGHUP to the session) doesn't take the server down.
pub fn spawn_detached(cmd: &mut Command) -> io::Result<()> {
    let new_session = || match unsafe { libc::setsid() } {
        -1 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    };
    // SAFETY: pre_exec runs between fork and exec, where only
    // async-signal-safe calls are allowed. setsid is one.
    unsafe { cmd.pre_exec(new_session) };
    cmd.spawn().map(|_| ())
}
