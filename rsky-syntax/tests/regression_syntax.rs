use rsky_syntax::aturi_validation::{
    ensure_valid_at_uri, ensure_valid_at_uri_regex, is_at_uri_string, ParseAtUriStringOptions,
};

/// ensure_valid_at_uri accepts a fragment containing percent-encoded
/// characters, agreeing with the strict parser.
#[test]
fn regression_aturi_percent_encoded_fragment_is_valid() {
    assert!(
        ensure_valid_at_uri("at://did:plc:asdf123#/%41").is_ok(),
        "percent-encoded fragment must be accepted (strict parse accepts it)"
    );
    assert!(is_at_uri_string(
        "at://did:plc:asdf123#/%41",
        &ParseAtUriStringOptions::default()
    ));
}

/// ensure_valid_at_uri_regex rejects a fragment whose percent-encoding is
/// invalid, agreeing with the hand-written validator and the strict parser.
#[test]
fn regression_aturi_regex_twin_rejects_invalid_percent_fragment() {
    assert!(
        ensure_valid_at_uri_regex("at://did:plc:asdf123#/%zz").is_err(),
        "invalid percent-encoding in fragment must be rejected (hand-written validator and strict parse reject it)"
    );
    assert!(ensure_valid_at_uri("at://did:plc:asdf123#/%zz").is_err());
    assert!(!is_at_uri_string(
        "at://did:plc:asdf123#/%zz",
        &ParseAtUriStringOptions::default()
    ));
}
