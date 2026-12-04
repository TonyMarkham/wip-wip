use crate::{
    ClientError, ClientResult,
    sign_in::{Attempt, SignInProblem, login_prompt::ask_for_login},
};

use proto::Login;

use std::path::PathBuf;

/// How many logins to ask for before giving up, as `sudo` and most password
/// prompts allow.
const MAX_LOGINS: u32 = 3;
/// Names the SSH agent's socket. Compared with where the server looked, to
/// spot a server started before the agent.
const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";

/// Sends a request with `send`, first without a login. While the server
/// answers that an HTTPS remote needs one, asks on the terminal and sends
/// the request again with it, up to [`MAX_LOGINS`] times.
///
/// # Errors
///
/// [`ClientError::Credentials`] when the server needs credentials this
/// client can't send (SSH), when there is no terminal to ask on, or when
/// every login was refused. Otherwise the errors `send` or the prompt
/// returns.
pub(crate) async fn with_logins<T>(
    mut send: impl AsyncFnMut(Option<Login>) -> ClientResult<Attempt<T>>,
) -> ClientResult<T> {
    let shell_agent = std::env::var_os(AUTH_SOCK_VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let mut attempt = send(None).await?;
    for _ in 0..MAX_LOGINS {
        let (url, needed) = match attempt {
            Attempt::Done(done) => return Ok(done),
            Attempt::CredentialsNeeded { url, needed } => (url, needed),
        };
        let problem = SignInProblem::new(&url, needed, shell_agent.as_deref());
        if !problem.wants_login() {
            return Err(ClientError::credentials(problem.to_string()));
        }
        let login = ask_for_login(&url, problem.to_string()).await?;
        attempt = send(Some(login)).await?;
    }
    match attempt {
        Attempt::Done(done) => Ok(done),
        Attempt::CredentialsNeeded { url, needed } => {
            let problem = SignInProblem::new(&url, needed, shell_agent.as_deref());
            Err(ClientError::credentials(format!(
                "{problem}, after {MAX_LOGINS} logins"
            )))
        }
    }
}
