use crate::{CommonError, CommonResult, unix::state_dir::state_dir};

use interprocess::local_socket::{
    GenericFilePath, ListenerOptions, Name, ToFsName as _, tokio::Listener,
};

/// File name of the socket inside the state folder.
const SOCKET_FILE_NAME: &str = "server.sock";

/// `<state_dir>/server.sock`. It's a file in your own private folder, so
/// unlike the Windows pipe it needs no user name to keep users apart.
///
/// # Errors
///
/// - [`CommonError::StateDir`] when the state folder can't be created.
/// - [`CommonError::SocketName`] when the path isn't a valid socket name.
pub fn socket_name() -> CommonResult<Name<'static>> {
    let path = state_dir()?.join(SOCKET_FILE_NAME);
    let shown = path.display().to_string();
    path.to_fs_name::<GenericFilePath>()
        .map_err(|e| CommonError::socket_name(format!("invalid socket path {shown}: {e}")))
}

/// Creates the server's socket. Folder permissions do the job of the
/// Windows access rule: other users can't reach a socket inside a 0700
/// folder. Must be called inside a tokio runtime.
///
/// # Errors
///
/// - [`CommonError::StateDir`] or [`CommonError::SocketName`] when the name can't be
///   built.
/// - [`CommonError::Bind`] when the socket can't be created.
pub fn bind_listener() -> CommonResult<Listener> {
    ListenerOptions::new()
        .name(socket_name()?)
        // A crashed server leaves its socket file behind, and binding to it
        // fails with AddrInUse. Deleting it is safe here: the server only
        // gets this far once it holds the lock, which proves no other server is alive.
        .try_overwrite(true)
        .create_tokio()
        .map_err(|e| CommonError::bind(format!("failed to create the server's socket: {e}")))
}
