use jaq_json::{read, Val};

/// The values of `input` and the offset at which each of them ends.
fn values_with_ends(input: &[u8]) -> Vec<(Val, usize)> {
    let mut values = read::Values::new(input);
    let mut read = Vec::new();
    while let Some(value) = values.next() {
        read.push((value.unwrap(), values.offset()));
    }
    assert_eq!(values.offset(), input.len());
    read
}

fn ends(input: &[u8]) -> Vec<usize> {
    values_with_ends(input).into_iter().map(|(_, end)| end).collect()
}

#[test]
fn offset_is_end_of_each_value() {
    let input = b"1 [2, 3]\n{\"a\": 4} \"x\" null 12";
    assert_eq!(ends(input), [1, 8, 17, 21, 26, 29]);
}

#[test]
fn number_ends_before_following_byte() {
    assert_eq!(ends(b"12 3"), [2, 4]);
    assert_eq!(ends(b"[1]2"), [3, 4]);
    assert_eq!(ends(b"12"), [2]);
}

#[test]
fn trailing_space_and_comments_are_read_with_next_value() {
    let input = b"1 # one\n2  # two\n";
    let mut values = read::Values::new(input);
    values.next().unwrap().unwrap();
    assert_eq!(values.offset(), 1);
    values.next().unwrap().unwrap();
    assert_eq!(values.offset(), 9);
    assert!(values.next().is_none());
    assert_eq!(values.offset(), input.len());
}

#[test]
fn values_yield_same_as_parse_many() {
    let input = b"1 b\"bytes\" NaN -Infinity {1: \"a number key\"} [true, false]";
    // NaN is not equal to itself, so the values are compared by how they print.
    let many: Vec<String> = read::parse_many(input)
        .map(|v| format!("{:?}", v.unwrap()))
        .collect();
    let values: Vec<String> = values_with_ends(input)
        .into_iter()
        .map(|(v, _)| format!("{v:?}"))
        .collect();
    assert_eq!(many, values);
}

#[test]
fn offset_stays_at_error() {
    let input = b"1 [2, }";
    let mut values = read::Values::new(input);
    values.next().unwrap().unwrap();
    let error = values.next().unwrap().unwrap_err();
    assert!(error.to_string().starts_with(&format!("byte offset {}:", values.offset())));
}
