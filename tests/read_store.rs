use std::ops::Range;

use message_search::{PassageInput, ReadStore, SermonInput};

fn write_opening(store: &mut ReadStore, text: &str, spans: &[Range<u32>]) -> String {
    store
        .write_sermon(&SermonInput {
            source_key: "fixture:sermon",
            title: "A fictional sermon",
            date_code: "00-0000",
            passages: &[PassageInput {
                source_key: "opening",
                passage_number: 1,
                text,
                spans,
            }],
        })
        .unwrap()
}

#[test]
fn inserting_text_preserves_original_anchor_and_citation_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sermons.sqlite");
    let mut store = ReadStore::open(&path).unwrap();
    let original_text = "🔔 Listen.\nKeep watch.";
    let sermon_id = write_opening(&mut store, original_text, &[0..10, 11..22]);
    let original = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);

    let corrected_text = "🔔 Please listen.\nKeep watch.";
    assert_eq!(
        write_opening(&mut store, corrected_text, &[0..17, 18..29]),
        sermon_id
    );
    drop(store);

    let store = ReadStore::open(path).unwrap();
    let current = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);
    assert_ne!(current.citation.passage_id, original.citation.passage_id);
    assert_eq!(current.text, corrected_text);
    let historical = store
        .passage(&original.citation.passage_id)
        .unwrap()
        .unwrap();
    assert_eq!(historical, original);
    let span = &historical.spans[1];
    assert_eq!((span.start, span.end), (11, 22));
    let utf16: Vec<_> = historical.text.encode_utf16().collect();
    assert_eq!(
        String::from_utf16(&utf16[span.start as usize..span.end as usize]).unwrap(),
        "Keep watch."
    );
}

#[test]
fn changing_span_boundaries_preserves_the_original_spans() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let text = "Listen again.";
    let sermon_id = write_opening(&mut store, text, &[0..6, 7..13]);
    let original = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);

    write_opening(&mut store, text, &[0..7, 7..13]);
    let current = store
        .sermon(&sermon_id)
        .unwrap()
        .unwrap()
        .passages
        .remove(0);
    assert_ne!(current.citation.passage_id, original.citation.passage_id);
    assert_eq!(current.spans[0].end, 7);
    assert_eq!(
        store.passage(&original.citation.passage_id).unwrap(),
        Some(original)
    );
}

#[test]
fn replacing_text_updates_search_but_preserves_old_lookup() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let sermon_id = write_opening(&mut store, "Keep watch.", std::slice::from_ref(&(0..11)));
    let old_page = store.search("watch", 20, 0).unwrap();
    let original = &old_page.items[0].citation;
    assert_eq!(old_page.items[0].snippet, "Keep watch.");

    assert_eq!(
        write_opening(&mut store, "Keep vigil.", std::slice::from_ref(&(0..11))),
        sermon_id
    );
    assert!(store.search("watch", 20, 0).unwrap().items.is_empty());
    let new_page = store.search("vigil", 20, 0).unwrap();
    let corrected = &new_page.items[0];
    assert_eq!(new_page.items.len(), 1);
    assert_ne!(corrected.citation.passage_id, original.passage_id);
    assert_eq!(corrected.snippet, "Keep vigil.");
    assert_eq!(store.search("keep", 20, 0).unwrap(), new_page);
    let historical = store.passage(&original.passage_id).unwrap().unwrap();
    assert_eq!(historical.text, "Keep watch.");
    assert_eq!(&historical.citation, original);
}

#[test]
fn ranks_phrases_and_pages_exact_ties_deterministically() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let fixtures = [
        ("a", "Listen, keep watch. Today."),
        ("b", "Listen, keep watch. Today."),
        ("c", "Listen, keep watch. Keep watch."),
        ("d", "Listen, keep a watch. Today."),
        ("e", "Keep watch. Today."),
    ];
    let ids = fixtures.map(|(source_key, text)| {
        let sermon_id = store
            .write_sermon(&SermonInput {
                source_key,
                title: source_key,
                date_code: "00-0000",
                passages: &[PassageInput {
                    source_key: "opening",
                    passage_number: 1,
                    text,
                    spans: std::slice::from_ref(&(0..text.encode_utf16().count() as u32)),
                }],
            })
            .unwrap();
        store
            .sermon(&sermon_id)
            .unwrap()
            .unwrap()
            .passages
            .remove(0)
            .citation
            .passage_id
    });
    let mut tied = [&ids[0], &ids[1]];
    tied.sort_unstable();
    let query = "\"KEEP watch\" LISTEN";
    for (offset, expected) in [&ids[2], tied[0], tied[1]].into_iter().enumerate() {
        let offset = offset as i64;
        let page = store.search(query, 1, offset).unwrap();
        assert_eq!(page.offset, offset);
        assert_eq!(page.limit, 1);
        assert_eq!(page.next_offset, (offset < 2).then_some(offset + 1));
        assert_eq!(page.items.len(), 1);
        let hit = &page.items[0];
        assert_eq!(&hit.citation.passage_id, expected);
        let passage = store.passage(expected).unwrap().unwrap();
        assert_eq!(hit.citation, passage.citation);
        assert_eq!(hit.snippet, passage.text);
    }
    for (query, offset) in [(query, 3), ("missing", 0), ("...!", 0), (query, i64::MAX)] {
        let page = store.search(query, 1, offset).unwrap();
        assert!(page.items.is_empty());
        assert_eq!(page.next_offset, None);
    }
}

#[test]
fn validates_search_inputs_at_the_store_boundary() {
    let store = ReadStore::open(":memory:").unwrap();
    for (query, limit, offset) in [
        (" ", 20, 0),
        ("word", 0, 0),
        ("word", 101, 0),
        ("word", 20, -1),
        ("word \"phrase", 20, 0),
    ] {
        assert!(matches!(
            store.search(query, limit, offset),
            Err(message_search::StoreError::InvalidInput(_))
        ));
    }
}
