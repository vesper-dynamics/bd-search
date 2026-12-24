//! Public grammar and stable row identities across bounded ranking.
use bd_search::{Query, Ranked};

#[test]
fn multi_term_alternatives_and_exclusions() {
    let q = Query::parse("^sudo dkr cmp !push | 'podman .log$").unwrap();
    assert!(q.find("sudo docker compose").is_some());
    assert!(q.find("sudo docker compose push").is_none());
    assert!(q.find("run sudo docker compose").is_none());
    assert!(q.find("PODMAN session.log").is_some());
    assert!(q.find("PODMAN session.log.bak").is_none());
    assert!(
        Query::parse(r"re:^GPU[0-9]+$")
            .unwrap()
            .find("GPU12")
            .is_some()
    );
    assert!(Query::parse("'abc").unwrap().find("axbxc").is_none());
}

#[test]
fn percentages_are_whole_word_edit_distance() {
    let q = Query::parse("~80 bluetooth").unwrap();
    let row = "▶ bluetoth fail";
    let m = q.find(row).unwrap();
    assert_eq!(m.similarity, Some(88));
    assert_eq!(&row[q.highlights(row)[0].clone()], "bluetoth");
    assert_eq!(q.find("bltth"), None);
    assert_eq!(q.find("bluetoth bluetooth").unwrap().similarity, Some(100));
    assert!(Query::parse("bltth").unwrap().find("Bluetooth").is_some());
}

#[test]
fn unicode_offsets_and_invalid_input() {
    let row = "α字🪶";
    let q = Query::parse("α🪶").unwrap();
    assert_eq!(q.highlights(row), [0..2, 5..9]);
    for bad in [
        "|", "a |", "!", "~101 a", "~0 a", "~80", "re:(", "^$", "a | | b",
    ] {
        assert!(Query::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn top_k_is_stable_and_counts_every_qualifying_row() {
    let q = Query::parse("dkr").unwrap();
    let mut hits = Ranked::<3>::default();
    for (id, text) in ["d---k---r", "docker", "docker", "dkr", "noise"]
        .iter()
        .enumerate()
    {
        if let Some(m) = q.find(text) {
            hits.offer(id, m);
        }
    }
    assert_eq!(hits.total(), 4);
    assert_eq!(
        hits.hits().iter().map(|(i, _)| *i).collect::<Vec<_>>(),
        [3, 1, 2]
    );
}
