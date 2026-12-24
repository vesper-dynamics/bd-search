//! Chunk boundaries, cancellations and retention must not change ranking.
use bd_search::{Query, Scan};

#[test]
fn every_split_has_the_same_answer() {
    let rows = ["🦀 blue", "blue", "no", "blue", "blueberry", "BLuE"];
    let query = Query::parse("'blue").unwrap();
    for split in 0..=rows.len() {
        let mut scan = Scan::<_, 3>::new(&query, &rows);
        let mut remaining = split;
        scan.advance(usize::MAX, || {
            let stop = remaining == 0;
            remaining = remaining.saturating_sub(1);
            stop
        });
        assert_eq!(scan.examined(), split);
        while !scan.advance(1, || false) {}
        assert_eq!(scan.matched(), 5);
        assert_eq!(
            scan.hits().iter().map(|x| x.0).collect::<Vec<_>>(),
            [1, 3, 4]
        );
        assert!(scan.advance(usize::MAX, || panic!("already complete")));
    }
}

#[test]
fn zero_capacity_still_counts() {
    let query = Query::parse("").unwrap();
    let mut scan = Scan::<_, 0>::new(&query, &["one", "two"]);
    assert!(!scan.advance(0, || false));
    assert!(scan.advance(2, || false));
    assert!(scan.hits().is_empty());
    assert_eq!(scan.matched(), 2);
}

#[test]
fn lazy_document_hits_cancel_and_keep_byte_columns() {
    use bd_search::{Find, Progress::*};
    let mut f = Find::literal(7, 3, (0, 0), "é").unwrap();
    let row = |i| Some(if i == 2 { "猫éé" } else { "other" });
    assert_eq!(f.advance(7, 2, row), Pending);
    assert_eq!(f.advance(7, 1, row), Found(2, 3..5));
    assert_eq!(f.advance(7, 1, row), Found(2, 5..7));
    assert_eq!(f.advance(8, 1, |_| panic!()), Stale);
    assert_eq!(f.advance(7, 1, row), End);
}
