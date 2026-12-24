//! Minimal standalone use of bd-search.
use bd_search::{Query, Scan};

fn main() -> Result<(), &'static str> {
    let query = Query::parse("bltth !debug")?;
    let rows = ["bluetooth ready", "bluetooth debug", "keyboard"];
    let mut scan = Scan::<_, 10>::new(&query, &rows);

    while !scan.advance(2, || false) {}
    for (id, _) in scan.hits() {
        println!("{}", rows[*id]);
    }
    Ok(())
}
