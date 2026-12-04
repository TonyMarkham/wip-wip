use crate::ErrorLocation;

use std::panic::Location;

#[test]
fn given_an_error_location_when_converted_then_file_line_and_column_are_kept() {
    // given
    let source = error_location::ErrorLocation::from(Location::caller());

    // when
    let converted = ErrorLocation::from(source);

    // then
    assert_eq!(converted.file, source.file);
    assert_eq!(converted.line, source.line);
    assert_eq!(converted.column, source.column);
}

#[test]
fn given_a_location_when_displayed_then_it_matches_error_location() {
    // given
    let source = error_location::ErrorLocation::from(Location::caller());
    let converted = ErrorLocation::from(source);

    // when
    let shown = converted.to_string();

    // then
    assert_eq!(shown, source.to_string());
}
