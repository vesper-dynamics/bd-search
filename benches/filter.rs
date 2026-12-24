//! Compare identical synthetic inputs without including corpus construction.
use bd_search::{Query, Ranked};
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), &'static str> {
    let rows: Vec<_> = (0..100_000)
        .map(|id| {
            format!(
                "{} {id}",
                if id % 31 == 0 {
                    "bluetooth controller reset"
                } else {
                    "system service healthy"
                }
            )
        })
        .collect();
    for term in [
        "bltth rst",
        "'controller !timeout",
        "re:^blue.*reset",
        "~80 bluetoth",
    ] {
        let query = Query::parse(term)?;
        let mut top = Ranked::<16>::default();
        let start = Instant::now();
        for (i, row) in rows.iter().enumerate() {
            if let Some(hit) = query.find(black_box(row)) {
                top.offer(i, hit)
            }
        }
        let elapsed = start.elapsed();
        assert_eq!(top.total(), rows.len().div_ceil(31));
        println!(
            "{term:<24}  {} rows   {} matches   {elapsed:?}",
            rows.len(),
            top.total()
        );
    }
    Ok(())
}
