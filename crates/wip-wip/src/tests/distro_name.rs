use crate::distro_name::DistroName;

#[test]
fn given_name_with_spaces_when_parsed_then_trimmed() {
    // given
    let input = "  Ubuntu ";

    // when
    let name: DistroName = input.parse().unwrap();

    // then
    assert_eq!(name.to_string(), "Ubuntu");
}

#[test]
fn given_blank_name_when_parsed_then_fails() {
    // given
    let input = "   ";

    // when
    let result = input.parse::<DistroName>();

    // then
    assert!(result.is_err());
}
