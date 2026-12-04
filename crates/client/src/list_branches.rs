use crate::{
    ClientError, ClientResult, login_prompt::ask_for_login, server_connection::ServerConnection,
    sign_in_problem::SignInProblem,
};

use common::RepoUrl;
use proto::{Branch, GetBranchesOutcome, GetBranchesResponse};

use std::path::PathBuf;

/// How many logins to ask for before giving up, as `sudo` and most password
/// prompts allow.
const MAX_LOGINS: u32 = 3;
/// Names the SSH agent's socket. Compared with where the server looked, to
/// spot a server started before the agent.
const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";

/// The branches the repository at `url` has right now. When an HTTPS remote
/// needs a login the server can't supply, asks you on the terminal and sends
/// the request again, up to [`MAX_LOGINS`] times.
///
/// # Errors
///
/// [`ClientError::Credentials`] when the server needs credentials this
/// client can't send (SSH), when there is no terminal to ask on, or when
/// every login was refused. Otherwise the errors a request or a prompt
/// returns.
pub(crate) async fn list_branches(
    server: &mut ServerConnection,
    url: &RepoUrl,
) -> ClientResult<Vec<Branch>> {
    let shell_agent = std::env::var_os(AUTH_SOCK_VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let mut outcome = outcome_of(server.get_branches(url, None).await?)?;
    for _ in 0..MAX_LOGINS {
        let needed = match outcome {
            GetBranchesOutcome::Branches(branches) => return Ok(branches.branches),
            GetBranchesOutcome::CredentialsNeeded(needed) => needed,
        };
        let problem = SignInProblem::new(url, needed, shell_agent.as_deref());
        if !problem.wants_login() {
            return Err(ClientError::credentials(problem.to_string()));
        }
        let login = ask_for_login(url, problem.to_string()).await?;
        outcome = outcome_of(server.get_branches(url, Some(login)).await?)?;
    }
    match outcome {
        GetBranchesOutcome::Branches(branches) => Ok(branches.branches),
        GetBranchesOutcome::CredentialsNeeded(needed) => {
            let problem = SignInProblem::new(url, needed, shell_agent.as_deref());
            Err(ClientError::credentials(format!(
                "{problem}, after {MAX_LOGINS} logins"
            )))
        }
    }
}

/// The reply's outcome, which a server always sets.
fn outcome_of(response: GetBranchesResponse) -> ClientResult<GetBranchesOutcome> {
    response
        .outcome
        .ok_or_else(|| ClientError::decode("the server's get-branches reply has no outcome"))
}
