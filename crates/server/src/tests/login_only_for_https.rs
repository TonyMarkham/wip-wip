use crate::{ServerError, routes::login_only_for_https};

use common::RepoUrl;
use git_ops::Login;

use std::error::Error;

const HTTPS_URL: &str = "https://github.com/TonyMarkham/wip-wip.git";
const SSH_URL: &str = "git@github.com:TonyMarkham/wip-wip.git";
const LOCAL_URL: &str = "/srv/git/wip-wip.git";

fn login() -> Login {
    Login::new("TonyMarkham", "ghp_not-a-real-token")
}

#[test]
fn given_an_https_url_when_checked_then_a_login_or_none_is_fine() -> Result<(), Box<dyn Error>> {
    // given
    let url: RepoUrl = HTTPS_URL.parse()?;
    let login = login();

    // when
    let with_login = login_only_for_https(&url, Some(&login));
    let without = login_only_for_https(&url, None);

    // then
    assert!(with_login.is_ok());
    assert!(without.is_ok());
    Ok(())
}

#[test]
fn given_ssh_and_local_urls_when_checked_then_a_login_is_refused_and_none_is_fine()
-> Result<(), Box<dyn Error>> {
    for text in [SSH_URL, LOCAL_URL] {
        // given
        let url: RepoUrl = text.parse()?;
        let login = login();

        // when
        let with_login = login_only_for_https(&url, Some(&login));
        let without = login_only_for_https(&url, None);

        // then
        assert!(
            matches!(with_login, Err(ServerError::InvalidRequest { .. })),
            "{text}"
        );
        assert!(without.is_ok(), "{text}");
    }
    Ok(())
}
