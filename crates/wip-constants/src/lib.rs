mod client;
mod proto;
mod proxy;
mod server;
mod transport;
mod workspace;

// -------------------------------------------------------------------------- //

pub use crate::{
    client::{
        CLIENT_BIN_NAME, CLIENT_CONNECT_SUBCOMMAND, SUPPORTED_ARCH, UNAME, UNAME_MACHINE_FLAG,
    },
    proto::{LEN_PREFIX_LEN, MAX_FRAME_LEN, PROTO_DIR, PROTO_FILES},
    proxy::{BUFFER_LEN, UPSTREAM_THREAD_NAME},
    server::{
        BUILD_ID_HEX_DIGITS, CONNECTION_THREAD_NAME, HOME_VAR, INSTALL_ROOT, LOG_FILE_NAME,
        LOG_ROOT, NEW_PROCESS_GROUP, POLL_INTERVAL, RUNTIME_DIR_VAR, RUNTIME_ROOT,
        SERVE_SUBCOMMAND, SERVER_BINARY_NAME, SERVER_VERSION, SOCKET_FILE_NAME, START_TIMEOUT,
        STICKY_BIT, WSL_SERVER_TARGET,
    },
    transport::{
        BYTE_ORDER_MARK, CD_FLAG, DISTRIBUTION_FLAG, EXEC_FLAG, HOME_DIR, INSTALL_SCRIPT,
        INSTALL_SCRIPT_NAME, LIST_FLAG, PROXY_SUBCOMMAND, QUIET_FLAG, SH, SH_COMMAND_FLAG, TEST,
        TEST_EXECUTABLE_FLAG, TEST_FALSE_CODE, TEST_TRUE_CODE, VERBATIM_PREFIX, WSL_EXE,
        WSL_UTF8_VAR, WSLPATH, WSLPATH_TO_LINUX_FLAG,
    },
    workspace::{PROFILE_DIR, TARGET_DIR, WORKSPACE_ROOT},
};

// -------------------------------------------------------------------------- //
