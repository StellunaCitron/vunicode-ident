#[path = "../specs/ucd.rs"]
mod ucd;
#[rustfmt::skip]
#[path = "../upstream/tests/tables/tables.rs"]
mod upstream;

#[test]
fn reference_ranges_match_upstream() {
    assert_eq!(unicode_ident::UNICODE_VERSION, (18, 0, 0));
    for &(_, ranges) in upstream::BY_NAME {
        assert!(ranges.iter().all(|&(start, end)| start <= end));
        assert!(ranges.windows(2).all(|pair| pair[0].1 < pair[1].0));
    }
    assert_eq!(
        upstream::BY_NAME,
        [
            ("XID_Continue", ucd::XID_CONTINUE.as_slice()),
            ("XID_Start", ucd::XID_START.as_slice()),
        ]
    );
}

#[test]
fn predicates_match_upstream_ranges() {
    fn contains(ranges: &[(u32, u32)], ch: char) -> bool {
        let code = ch as u32;
        let i = ranges.partition_point(|&(_, end)| end < code);
        ranges.get(i).is_some_and(|&(start, _)| start <= code)
    }

    for ch in '\0'..=char::MAX {
        assert_eq!(
            unicode_ident::is_xid_start(ch),
            contains(upstream::XID_START, ch),
            "XID_Start: {ch:?}"
        );
        assert_eq!(
            unicode_ident::is_xid_continue(ch),
            contains(upstream::XID_CONTINUE, ch),
            "XID_Continue: {ch:?}"
        );
    }
}
