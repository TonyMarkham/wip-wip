use crate::{GitError, ObjectId};

/// A full SHA-1 ID, in lowercase as git shows it.
const FULL_ID: &str = "d631f1c4890df0bffaa476b95bfb2fa183210ce7";
/// The same ID in uppercase.
const FULL_ID_UPPERCASE: &str = "D631F1C4890DF0BFFAA476B95BFB2FA183210CE7";
/// The same ID abbreviated, as `git log --oneline` shows it.
const SHORT_ID: &str = "d631f1c";
/// The right length, but not hex.
const NOT_HEX: &str = "z631f1c4890df0bffaa476b95bfb2fa183210ce7";

#[test]
fn given_a_full_id_when_parsed_then_it_shows_as_the_same_hex() -> Result<(), GitError> {
    // given
    let text = FULL_ID;

    // when
    let id: ObjectId = text.parse()?;

    // then
    assert_eq!(id.to_string(), FULL_ID);
    Ok(())
}

#[test]
fn given_an_uppercase_id_when_parsed_then_it_shows_in_lowercase() -> Result<(), GitError> {
    // given
    let text = FULL_ID_UPPERCASE;

    // when
    let id: ObjectId = text.parse()?;

    // then
    assert_eq!(id.to_string(), FULL_ID);
    Ok(())
}

#[test]
fn given_an_abbreviated_id_when_parsed_then_it_is_refused_rather_than_padded() {
    // given
    let text = SHORT_ID;

    // when
    let parsed = text.parse::<ObjectId>();

    // then
    assert!(matches!(parsed, Err(GitError::InvalidObjectId { .. })));
}

#[test]
fn given_a_string_that_is_not_hex_when_parsed_then_it_is_refused() {
    // given
    let text = NOT_HEX;

    // when
    let parsed = text.parse::<ObjectId>();

    // then
    assert!(matches!(parsed, Err(GitError::InvalidObjectId { .. })));
}
