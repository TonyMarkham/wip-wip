use crate::{CommonError, CommonResult, app::APP_NAME};

use interprocess::{
    local_socket::{GenericNamespaced, ListenerOptions, Name, ToNsName as _, tokio::Listener},
    os::windows::{local_socket::ListenerOptionsExt as _, security_descriptor::SecurityDescriptor},
};

/// Environment variable holding the signed-in user's name.
const USERNAME: &str = "USERNAME";

/// Access rule for the pipe, in SDDL ("Security Descriptor String Format"
/// in Microsoft's Windows docs): `D:P` is a protected list that inherits
/// nothing, and the two `(A;;GA;;;…)` entries give full access to SYSTEM
/// (`SY`) and to the pipe's owner (`OW`) only.
const PIPE_SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;OW)";

/// `\\.\pipe\wip-wip-<user>`. Pipe names are shared by the whole machine,
/// so the user name keeps each user's server separate.
///
/// # Errors
///
/// [`CommonError::SocketName`] when `USERNAME` isn't set or the name is invalid.
pub fn socket_name() -> CommonResult<Name<'static>> {
    let user = std::env::var(USERNAME)
        .map_err(|e| CommonError::socket_name(format!("failed to read {USERNAME}: {e}")))?;
    format!("{APP_NAME}-{user}")
        .to_ns_name::<GenericNamespaced>()
        .map_err(|e| CommonError::socket_name(format!("invalid pipe name for user {user}: {e}")))
}

/// Creates the server's pipe. Only SYSTEM and the pipe's owner (you) may
/// connect. Must be called inside a tokio runtime.
///
/// # Errors
///
/// - [`CommonError::SocketName`] when the pipe name can't be built.
/// - [`CommonError::Bind`] when the access rule or the pipe can't be created.
pub fn bind_listener() -> CommonResult<Listener> {
    let sddl = widestring::U16CString::from_str(PIPE_SDDL)
        .map_err(|e| CommonError::bind(format!("invalid security descriptor {PIPE_SDDL}: {e}")))?;
    let descriptor = SecurityDescriptor::deserialize(&sddl).map_err(|e| {
        CommonError::bind(format!(
            "failed to parse security descriptor {PIPE_SDDL}: {e}"
        ))
    })?;
    ListenerOptions::new()
        .name(socket_name()?)
        .security_descriptor(descriptor)
        .create_tokio()
        .map_err(|e| CommonError::bind(format!("failed to create the server's named pipe: {e}")))
}
