use crate::{ClientError, ClientResult};

use common::RepoUrl;
use proto::Login;

use std::io::{self, BufRead as _, IsTerminal as _, Write as _};

/// Asks on the terminal for a user name and a password or token to sign in
/// to `url`, first saying `why`. The password isn't echoed.
///
/// # Errors
///
/// [`ClientError::Credentials`] when stdin isn't a terminal or no user name
/// is given, and [`ClientError::Prompt`] when the terminal can't be read or
/// written.
pub(crate) async fn ask_for_login(url: &RepoUrl, why: String) -> ClientResult<Login> {
    let url = url.to_string();
    // Reading the terminal blocks, so it runs off the async thread.
    tokio::task::spawn_blocking(move || read_login(&url, &why))
        .await
        .map_err(|e| {
            ClientError::prompt(format!("the login prompt stopped before finishing: {e}"))
        })?
}

fn read_login(url: &str, why: &str) -> ClientResult<Login> {
    if !io::stdin().is_terminal() {
        return Err(ClientError::credentials(format!(
            "{why}, and stdin isn't a terminal to ask for one on"
        )));
    }
    {
        let mut stderr = io::stderr().lock();
        write!(stderr, "{why}.\nUsername for {url}: ")
            .and_then(|()| stderr.flush())
            .map_err(|e| ClientError::prompt(format!("failed to write the login prompt: {e}")))?;
    }
    let mut username = String::new();
    io::stdin()
        .lock()
        .read_line(&mut username)
        .map_err(|e| ClientError::prompt(format!("failed to read the user name: {e}")))?;
    let username = username.trim().to_owned();
    if username.is_empty() {
        return Err(ClientError::credentials(format!(
            "{why}, and no user name was given"
        )));
    }
    let password = rpassword::prompt_password(format!("Password or token for {username}: "))
        .map_err(|e| ClientError::prompt(format!("failed to read the password: {e}")))?;
    Ok(Login { username, password })
}
