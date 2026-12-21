use std::borrow::Cow;

use scryer_codec::text;

#[test]
fn utf8_view() {
    let bytes = "héllo".as_bytes();
    let view = text::utf8(bytes).unwrap();
    assert_eq!(view, "héllo");
    assert_eq!(view.as_ptr(), bytes.as_ptr());
    assert_eq!(text::utf8(b"ab\xffcd").unwrap_err().valid_up_to(), 2);
}

#[test]
fn owned_reuses_the_allocation() {
    let bytes = b"valid text".to_vec();
    let pointer = bytes.as_ptr();
    let owned = text::utf8_owned(bytes).unwrap();
    assert_eq!(owned, "valid text");
    assert_eq!(owned.as_ptr(), pointer);

    let error = text::utf8_owned(b"a\xff".to_vec()).unwrap_err();
    assert_eq!(error.into_bytes(), b"a\xff");
}

#[test]
fn owned_lossy_copies_only_invalid_input() {
    let bytes = b"valid text".to_vec();
    let pointer = bytes.as_ptr();
    let owned = text::utf8_owned_lossy(bytes);
    assert_eq!(owned.as_ptr(), pointer);
    assert_eq!(text::utf8_owned_lossy(b"a\xffb".to_vec()), "a\u{fffd}b");
}

#[test]
fn lossy_view_borrows_valid_input() {
    assert!(matches!(text::utf8_lossy(b"ok"), Cow::Borrowed("ok")));
    assert_eq!(text::utf8_lossy(b"a\xff"), "a\u{fffd}");
}

#[test]
fn lossy_view_of_valid_input_is_the_input_itself() {
    let bytes = "caf\u{e9} \u{1f3ac}".as_bytes();
    let view = text::utf8_lossy(bytes);
    match &view {
        Cow::Borrowed(borrowed) => {
            assert_eq!(borrowed.as_ptr(), bytes.as_ptr());
            assert_eq!(borrowed.len(), bytes.len());
        }
        Cow::Owned(_) => panic!("valid input was copied"),
    }
    assert!(matches!(text::utf8_lossy(b""), Cow::Borrowed("")));
    assert!(matches!(text::utf8_lossy(b"\xff"), Cow::Owned(_)));
}
