//! The one pass over values a careless or hostile sender writes: each is refused where it stands,
//! within the receiver's limits, before any memory is set aside for a length it declares.

use super::*;

/// Walks `bytes` as one value at the first level, and refuses bytes after it.
fn walk(bytes: &[u8], limits: &Limits) -> Result<Range<usize>, DecodeError> {
    let mut walk = Walk::new(bytes, limits);
    let value = walk.value(1)?;
    walk.finish()?;
    Ok(value)
}

fn refusal(bytes: &[u8]) -> DecodeError {
    walk(bytes, &Limits::default()).unwrap_err()
}

/// A value of `depth` levels, each an array that holds the next.
fn nested(depth: usize) -> Vec<u8> {
    let mut value = vec![0x81; depth - 1];
    value.push(0x80);
    value
}

#[test]
fn a_value_is_walked_whole_and_its_place_given() {
    // [1, {"k": [true, null]}, h'00']
    let value = [0x83, 0x01, 0xa1, 0x61, b'k', 0x82, 0xf5, 0xf6, 0x41, 0x00];
    assert_eq!(walk(&value, &Limits::default()).unwrap(), 0..value.len());
}

#[test]
fn what_no_envelope_holds_is_refused_inside_a_value() {
    let cases: [(&[u8], &str); 4] = [
        (&[0x9f, 0x01, 0xff], "an item of indefinite length"),
        (&[0xc1, 0x1a, 0x51, 0x4b, 0x67, 0xb0], "a tag"),
        (&[0xf7], "undefined"),
        (&[0xff], "a break"),
    ];
    for (value, what) in cases {
        let within = [&[0x81][..], value].concat();
        assert_eq!(refusal(&within), DecodeError::Excluded { at: 1, what }, "{value:02x?} in an array");
    }
}

// A key written twice is one key, however it is written: in a longer head, or as a float of
// another width. Each case gives a map with its second key's place in it.
#[test]
fn a_map_that_holds_a_key_twice_is_refused_however_the_key_is_written() {
    let cases: [(Vec<u8>, usize); 5] = [
        (vec![0xa2, 0x61, b'k', 0x01, 0x61, b'k', 0x02], 4),
        (vec![0xa2, 0x01, 0x00, 0x18, 0x01, 0x00], 3),
        (vec![0xa2, 0xf9, 0x3c, 0x00, 0x00, 0xfb, 0x3f, 0xf0, 0, 0, 0, 0, 0, 0, 0x00], 5),
        (vec![0x81, 0xa2, 0x41, 0x00, 0xf6, 0x41, 0x00, 0xf6], 5),
        (vec![0xa2, 0xf6, 0x00, 0xf6, 0x01], 3),
    ];
    for (value, second) in cases {
        assert_eq!(refusal(&value), DecodeError::DuplicateKey { at: second }, "{value:02x?}");
    }
    // 1 and 1.0 are two keys, and so are 0.0 and -0.0.
    assert!(walk(&[0xa2, 0x01, 0x00, 0xf9, 0x3c, 0x00, 0x00], &Limits::default()).is_ok());
    assert!(walk(&[0xa2, 0xf9, 0x00, 0x00, 0x00, 0xf9, 0x80, 0x00, 0x00], &Limits::default()).is_ok());
}

#[test]
fn a_map_key_that_is_an_array_or_a_map_is_refused() {
    for value in [vec![0xa1, 0x80, 0x00], vec![0xa1, 0xa0, 0x00]] {
        assert_eq!(refusal(&value), DecodeError::Excluded { at: 1, what: "a map key that is an array or a map" }, "{value:02x?}");
    }
}

#[test]
fn a_value_nested_deeper_than_the_limit_is_refused_where_the_level_too_many_begins() {
    let limits = Limits { max_depth: 8, ..Limits::default() };
    assert!(walk(&nested(8), &limits).is_ok());
    assert_eq!(walk(&nested(9), &limits).unwrap_err(), DecodeError::TooDeep { at: 8, limit: 8 });
}

#[test]
fn more_items_than_the_limit_are_refused_at_the_first_one_too_many() {
    let limits = Limits { max_items: 4, ..Limits::default() };
    assert!(walk(&[0x83, 0x01, 0x02, 0x03], &limits).is_ok());
    assert_eq!(walk(&[0x84, 0x01, 0x02, 0x03, 0x04], &limits).unwrap_err(), DecodeError::TooManyItems { at: 4, limit: 4 });
}

// An array that claims more elements than any memory holds, in a few bytes: the walk reads the
// elements one by one and runs out of bytes, setting nothing aside for the count.
#[test]
fn a_count_larger_than_the_bytes_hold_is_refused_as_cut_short_without_trusting_it() {
    let claims = [0x9b, 0x0f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01];
    assert_eq!(refusal(&claims), DecodeError::Truncated { at: 10 });
    let pairs = [0xbb, 0x0f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
    assert_eq!(refusal(&pairs), DecodeError::Truncated { at: 9 });
}

#[test]
fn a_walk_within_a_byte_strings_content_counts_on_from_the_walk_before_it() {
    // h'830102 03': a byte string whose content holds an array of three.
    let bytes = [0x44, 0x83, 0x01, 0x02, 0x03];
    let mut outer = Walk::new(&bytes, &Limits { max_items: 4, ..Limits::default() });
    let content = outer.byte_string(1, "a byte string").unwrap();
    assert_eq!(content, 1..5);
    let mut inner = Walk::within(&bytes, content, &Limits { max_items: 4, ..Limits::default() }, outer.counted());
    assert_eq!(inner.value(1).unwrap_err(), DecodeError::TooManyItems { at: 4, limit: 4 }, "the byte string is the first of four items");
}
