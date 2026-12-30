use rsky_syntax::datetime::normalize_datetime;

/// normalize_datetime accepts timezone-less datetimes with a fractional
/// part of any digit count, normalizing the fraction to milliseconds.
#[test]
fn regression_normalize_datetime_naive_short_fraction() {
    for input in [
        "1985-04-12T23:20:50.0",
        "1985-04-12T23:20:50.12",
        "1985-04-12T23:20:50.1234",
    ] {
        assert!(
            normalize_datetime(input).is_ok(),
            "normalize_datetime must accept timezone-less datetimes with arbitrary \
             fractional precision (doc contract); failed for {:?} with a clean Err \
             that normalize_datetime_always silently turns into the epoch",
            input
        );
    }
}
