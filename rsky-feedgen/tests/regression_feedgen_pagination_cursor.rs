use rsky_feedgen::apis::{decode_feed_cursor, encode_feed_cursor, FeedCursorColumn};
use rsky_feedgen::models::Post;
use std::panic::{catch_unwind, AssertUnwindSafe};

const BASE_MS: i64 = 1_700_000_000_000;

fn dt_from_millis(ms: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp_millis(ms).expect("test timestamps in range")
}

fn mk_post(uri: &str, created_ms: i64, indexed_ms: i64, cid: &str) -> Post {
    Post {
        uri: uri.into(),
        cid: cid.into(),
        indexed_at: dt_from_millis(indexed_ms),
        created_at: dt_from_millis(created_ms),
        ..Default::default()
    }
}

/// decode(encode(t)) == t: the cursor's millisecond part survives the round
/// trip.
#[test]
fn cursor_roundtrip_preserves_millisecond_precision() {
    for ms in [0i64, 1, 123, 229, 230, 231, 500, 999] {
        let created = BASE_MS + ms;
        let p = mk_post(
            "at://did:plc:a/app.bsky.feed.post/r1",
            created,
            created,
            "cid1",
        );
        let cursor = encode_feed_cursor(&p, FeedCursorColumn::CreatedAt);
        let (decoded, cid) = decode_feed_cursor(&cursor)
            .expect("valid cursor must not error")
            .expect("parseable timestamp must decode");
        assert_eq!(cid, "cid1");
        assert_eq!(
            decoded, p.created_at,
            "millis={ms}: cursor round trip lost precision (decoded {:?}, \
             expected {:?})",
            decoded, p.created_at
        );
    }
}

/// encode_feed_cursor encodes the column the caller selects, and the
/// CreatedAt and IndexedAt columns are not conflated.
#[test]
fn cursor_encodes_the_requested_column() {
    let created = BASE_MS + 230;
    let indexed = created + 2_000;
    let p = mk_post(
        "at://did:plc:a/app.bsky.feed.post/r1",
        created,
        indexed,
        "zzz",
    );

    let c1 = encode_feed_cursor(&p, FeedCursorColumn::CreatedAt);
    let (d1, _) = decode_feed_cursor(&c1).unwrap().unwrap();
    assert_eq!(d1, p.created_at, "CreatedAt column must encode created_at");

    let c2 = encode_feed_cursor(&p, FeedCursorColumn::IndexedAt);
    let (d2, _) = decode_feed_cursor(&c2).unwrap().unwrap();
    assert_eq!(d2, p.indexed_at, "IndexedAt column must encode indexed_at");
    assert_ne!(d1, d2, "the two columns must not be conflated");
}

/// decode_feed_cursor returns an error, rather than panicking, for a cursor
/// timestamp outside chrono's representable range.
#[test]
fn out_of_range_cursor_rejected_not_panicked() {
    for cursor in ["9223372036854775807::x", "-9223372036854775808::x"] {
        let owned = cursor.to_string();
        let out = catch_unwind(AssertUnwindSafe(move || decode_feed_cursor(&owned)));
        assert!(
            out.is_ok(),
            "decode_feed_cursor PANICKED on {cursor:?} (chrono overflow); \
             contract: reject with Err"
        );
        assert!(
            out.unwrap().is_err(),
            "out-of-range cursor {cursor:?} must be rejected"
        );
    }
}

/// decode_feed_cursor's error classification is unchanged: a cursor without
/// exactly two "::" parts is an error, an unparseable timestamp decodes to
/// None, and extra "::" segments are truncated.
#[test]
fn malformed_cursor_classification_preserved() {
    assert!(decode_feed_cursor("justoneword").is_err());
    assert_eq!(decode_feed_cursor("notanumber::cid").unwrap(), None);
    assert_eq!(decode_feed_cursor("::cid").unwrap(), None);
    assert!(decode_feed_cursor("1700000000500::cid").unwrap().is_some());
    let (dt, cid) = decode_feed_cursor("1700000000500::mycid::extra")
        .unwrap()
        .unwrap();
    assert_eq!(cid, "mycid");
    assert_eq!(dt.timestamp(), 1_700_000_000);
}

fn keyset_walk(
    posts: &[Post],
    column: FeedCursorColumn,
    filter_on_created: bool,
    limit: usize,
    max_pages: usize,
) -> Vec<String> {
    let key = |p: &Post| {
        if filter_on_created {
            p.created_at
        } else {
            p.indexed_at
        }
    };
    let mut boundary: Option<(chrono::DateTime<chrono::Utc>, String)> = None;
    let mut seen = Vec::new();
    for _ in 0..max_pages {
        let mut filtered: Vec<&Post> = posts
            .iter()
            .filter(|p| match &boundary {
                None => true,
                Some((dt, cid_c)) => key(p) < *dt || (key(p) == *dt && p.cid < *cid_c),
            })
            .collect();
        filtered.sort_by(|a, b| key(b).cmp(&key(a)).then_with(|| b.cid.cmp(&a.cid)));
        if filtered.is_empty() {
            break;
        }
        let page: Vec<String> = filtered.iter().take(limit).map(|p| p.uri.clone()).collect();
        seen.extend(page.iter().cloned());
        let last = filtered[limit.min(filtered.len()) - 1];
        boundary = decode_feed_cursor(&encode_feed_cursor(last, column))
            .expect("cursor must decode without error");
    }
    seen
}

/// Each of the three witness datasets paginates with every post returned
/// exactly once: the walk terminates and covers each post once.
#[test]
fn keyset_walk_terminates_and_covers_once() {
    // Witness 1: a sub-230ms cluster (non-termination case).
    let w1: Vec<Post> = (0..6)
        .map(|k| {
            let created = BASE_MS + 5_000 + (15 + k * 10) as i64;
            mk_post(
                &format!("at://did:plc:a/app.bsky.feed.post/r{k}"),
                created,
                created,
                &format!("cid{k}"),
            )
        })
        .collect();

    // Witness 2: a gap between the decoded and true boundary (omission case).
    let w2 = vec![
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p1",
            BASE_MS + 9_900,
            BASE_MS + 9_900,
            "cid1",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p2",
            BASE_MS + 9_700,
            BASE_MS + 9_700,
            "cid2",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p3",
            BASE_MS + 9_500,
            BASE_MS + 9_500,
            "cid3",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p4",
            BASE_MS + 9_300,
            BASE_MS + 9_300,
            "cid4",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p5",
            BASE_MS - 100,
            BASE_MS - 100,
            "cid5",
        ),
    ];

    // Witness 3: an indexed-at cursor column (duplication case).
    let w3 = vec![
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p4",
            BASE_MS + 17_230,
            BASE_MS + 18_830,
            "aaa",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p3",
            BASE_MS + 16_230,
            BASE_MS + 17_830,
            "zzz",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p2",
            BASE_MS + 15_230,
            BASE_MS + 16_830,
            "mmm",
        ),
        mk_post(
            "at://did:plc:a/app.bsky.feed.post/p1",
            BASE_MS + 14_230,
            BASE_MS + 15_830,
            "bbb",
        ),
    ];

    for (name, posts, limit) in [
        ("sub-230ms cluster (non-termination witness)", &w1, 3),
        (
            "gap between decoded and true boundary (omission witness)",
            &w2,
            3,
        ),
        ("indexed-at cursor column (duplication witness)", &w3, 2),
    ] {
        let seen = keyset_walk(posts, FeedCursorColumn::CreatedAt, true, limit, 64);
        assert_eq!(
            seen.len(),
            posts.len(),
            "{name}: contract violated — expected {} entries (each post once), \
             got {}: {seen:?}",
            posts.len(),
            seen.len()
        );
        for p in posts {
            assert_eq!(
                seen.iter().filter(|u| **u == p.uri).count(),
                1,
                "{name}: {} appeared != 1 time; walk produced {seen:?}",
                p.uri
            );
        }
    }
}
