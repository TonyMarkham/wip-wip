use crate::{CommonError, CommonResult, RepoUrl, Transport};

#[test]
fn given_an_scp_like_address_when_parsed_then_it_is_kept_and_reached_over_ssh() -> CommonResult<()>
{
    // given
    let address = "git@github.com:TonyMarkham/wip-wip.git";

    // when
    let url: RepoUrl = address.parse()?;

    // then
    assert_eq!(url.as_str(), address);
    assert_eq!(url.transport(), Transport::Ssh);
    Ok(())
}

#[test]
fn given_an_ssh_scheme_address_when_parsed_then_it_is_kept_and_reached_over_ssh() -> CommonResult<()>
{
    // given
    let address = "ssh://git@github.com/TonyMarkham/wip-wip.git";

    // when
    let url: RepoUrl = address.parse()?;

    // then
    assert_eq!(url.as_str(), address);
    assert_eq!(url.transport(), Transport::Ssh);
    Ok(())
}

#[test]
fn given_an_https_address_when_parsed_then_it_is_kept_and_reached_over_https() -> CommonResult<()> {
    // given
    let address = "https://github.com/TonyMarkham/wip-wip.git";

    // when
    let url: RepoUrl = address.parse()?;

    // then
    assert_eq!(url.as_str(), address);
    assert_eq!(url.transport(), Transport::Https);
    Ok(())
}

#[test]
fn given_an_https_address_with_a_user_and_port_when_parsed_then_it_is_reached_over_https()
-> CommonResult<()> {
    // given
    let address = "https://TonyMarkham@github.com:443/TonyMarkham/wip-wip.git";

    // when
    let url: RepoUrl = address.parse()?;

    // then
    assert_eq!(url.transport(), Transport::Https);
    Ok(())
}

#[test]
fn given_an_https_address_with_a_password_when_parsed_then_it_is_rejected_without_echoing_it() {
    // given
    let address = "https://TonyMarkham:s3cret@github.com/TonyMarkham/wip-wip.git";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(
        &result,
        Err(CommonError::InvalidRepoUrl { message, .. }) if !message.contains("s3cret")
    ));
}

#[test]
fn given_an_https_address_without_a_path_when_parsed_then_it_is_rejected() {
    // given
    let address = "https://github.com/";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_an_https_address_with_an_empty_user_when_parsed_then_it_is_rejected() {
    // given
    let address = "https://@github.com/TonyMarkham/wip-wip.git";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_a_plain_http_address_when_parsed_then_it_is_rejected() {
    // given
    let address = "http://github.com/TonyMarkham/wip-wip.git";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_an_address_without_a_user_when_parsed_then_it_is_rejected() {
    // given
    let address = "github.com:TonyMarkham/wip-wip.git";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_an_address_without_a_path_when_parsed_then_it_is_rejected() {
    // given
    let address = "git@github.com:";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_a_local_path_when_parsed_then_it_is_rejected() {
    // given
    let address = "./repos/git@host:path";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}

#[test]
fn given_an_address_with_whitespace_when_parsed_then_it_is_rejected() {
    // given
    let address = "git@github.com:Tony Markham/wip-wip.git";

    // when
    let result = address.parse::<RepoUrl>();

    // then
    assert!(matches!(result, Err(CommonError::InvalidRepoUrl { .. })));
}
