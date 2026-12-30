use rsky_syntax::aturi::AtUri;

/// AtUri::set_collection replaces the collection segment of a public URI,
/// and get_collection returns the value set_collection stored.
#[test]
fn regression_aturi_set_collection_replaces_collection() {
    let mut uri = AtUri::new("at://foo.com/com.example.foo/123".to_string(), None).unwrap();
    uri.set_collection("com.example.bar".to_string()).unwrap();
    assert_eq!(
        uri.get_collection(),
        "com.example.bar",
        "set_collection did not change get_collection (got {})",
        uri.get_collection()
    );
    assert_eq!(uri.to_string(), "at://foo.com/com.example.bar/123");
}

/// AtUri::set_rkey replaces the rkey segment of a public URI, leaving the
/// collection unchanged.
#[test]
fn regression_aturi_set_rkey_replaces_rkey() {
    let mut uri = AtUri::new("at://foo.com/com.example.foo/123".to_string(), None).unwrap();
    uri.set_rkey("999".to_string()).unwrap();
    assert_eq!(
        uri.get_rkey(),
        "999",
        "set_rkey did not change get_rkey (got {})",
        uri.get_rkey()
    );
    assert_eq!(uri.to_string(), "at://foo.com/com.example.foo/999");

    let mut uri2 = AtUri::new("at://foo.com/onlycoll".to_string(), None).unwrap();
    uri2.set_rkey("999".to_string()).unwrap();
    assert_eq!(uri2.to_string(), "at://foo.com/onlycoll/999");
}
