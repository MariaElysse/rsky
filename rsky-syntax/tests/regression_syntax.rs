use rsky_syntax::aturi::AtUri;

/// AtUri::set_search rejects input that does not start with '?', '#', or
/// '/', returning an error and leaving the existing search untouched.
#[test]
fn regression_aturi_set_search_malformed_preserves_search() {
    let mut uri = AtUri::new("at://foo.com/a?x=1".to_string(), None).expect("anchor");
    let result = uri.set_search("a=b".to_string());
    let search = uri.get_search().expect("get_search");
    let preserved = search.as_deref() == Some("x=1");
    assert!(
        result.is_err() || preserved,
        "set_search(\"a=b\") must Err or preserve the existing search; \
         today it returns Ok and silently clears it (href is now {})",
        uri.to_string()
    );

    let mut uri = AtUri::new("at://foo.com/a?x=1&y=2".to_string(), None).expect("anchor");
    let result = uri.set_search("k=v".to_string());
    let search = uri.get_search().expect("get_search");
    let preserved = search.as_deref() == Some("x=1&y=2");
    assert!(
        result.is_err() || preserved,
        "same silent-clear for multi-pair search (href is now {})",
        uri.to_string()
    );
}
