use message_search::{
    AnnotationAnchor, AnnotationKind, AnnotationSort, NewAnnotation, Passage, PassageInput,
    ReadStore, SermonInput,
};

fn write_passage(
    store: &mut ReadStore,
    key: &str,
    title: &str,
    passage_number: u32,
    text: &str,
) -> Passage {
    let id = store
        .write_sermon(&SermonInput {
            source_key: key,
            title,
            date_code: "00-0000",
            passages: &[PassageInput {
                source_key: "fixture-passage",
                passage_number,
                text,
                spans: std::slice::from_ref(&(0..text.encode_utf16().count() as u32)),
            }],
        })
        .unwrap();
    store.sermon(&id).unwrap().unwrap().passages.remove(0)
}

fn note_on(passage: &Passage, body: &str) -> NewAnnotation {
    NewAnnotation {
        passage_id: passage.citation.passage_id.clone(),
        anchor: AnnotationAnchor::Span {
            span_id: passage.spans[0].span_id.clone(),
        },
        kind: AnnotationKind::Note,
        body: Some(body.into()),
        color: None,
    }
}

#[test]
fn persists_annotations_and_lists_in_both_orders() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("annotations.sqlite");
    let mut store = ReadStore::open(&path).unwrap();
    let zebra = write_passage(&mut store, "z", "Zebra", 1, "The zebra.");
    let later_paragraph = write_passage(&mut store, "a2", "Ant", 10, "Ant passage ten.");
    let earlier_paragraph = write_passage(&mut store, "a1", "Ant", 2, "Ant passage two.");

    let zebra_note = store.create_annotation(note_on(&zebra, "First")).unwrap();
    let later_note = store
        .create_annotation(note_on(&later_paragraph, "Second"))
        .unwrap();
    let earlier_note = store
        .create_annotation(note_on(&earlier_paragraph, "Third"))
        .unwrap();
    drop(store);

    let store = ReadStore::open(path).unwrap();
    let mut created = vec![zebra_note.clone(), later_note.clone(), earlier_note.clone()];
    created.sort_by(|left, right| {
        (&left.created_at, &left.annotation_id).cmp(&(&right.created_at, &right.annotation_id))
    });
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        created
    );
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Sermon)
            .unwrap(),
        vec![earlier_note, later_note, zebra_note.clone()],
    );
    assert_eq!(
        store
            .list_annotations(Some(&zebra.citation.passage_id), AnnotationSort::Sermon)
            .unwrap(),
        vec![zebra_note],
    );
    assert!(
        store
            .list_annotations(Some("unknown"), AnnotationSort::Created)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn legacy_migration_assigns_only_unowned_annotations_and_preserves_records() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("annotations.sqlite");
    let mut store = ReadStore::open(&path).unwrap();
    let passage = write_passage(&mut store, "source", "Source", 1, "Attend.");
    let legacy = store
        .create_annotation(note_on(&passage, "Keep this note"))
        .unwrap();
    assert_eq!(
        store.assign_unowned_annotations("auth0|user-123").unwrap(),
        1
    );
    assert_eq!(
        store.assign_unowned_annotations("auth0|user-123").unwrap(),
        0
    );

    let assigned: String = rusqlite::Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT owner_subject FROM annotations WHERE id = ?1",
            [&legacy.annotation_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(assigned, "auth0|user-123");
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        vec![legacy]
    );
    assert!(store.assign_unowned_annotations("  ").is_err());
}

#[test]
fn annotations_are_isolated_by_owner_and_legacy_rows_stay_hidden() {
    use message_search::{AnnotationPatch, StoreError};

    let mut store = ReadStore::open(":memory:").unwrap();
    let passage = write_passage(&mut store, "source", "Source", 1, "Attend.");
    let alice = store
        .create_annotation_for_owner(note_on(&passage, "Alice"), Some("auth0|alice"))
        .unwrap();
    let bob = store
        .create_annotation_for_owner(note_on(&passage, "Bob"), Some("auth0|bob"))
        .unwrap();
    let legacy = store
        .create_annotation(note_on(&passage, "Legacy"))
        .unwrap();

    assert_eq!(
        store
            .list_annotations_for_owner(None, AnnotationSort::Created, Some("auth0|alice"))
            .unwrap(),
        vec![alice.clone()]
    );
    assert_eq!(
        store
            .list_annotations_for_owner(None, AnnotationSort::Created, Some("auth0|bob"))
            .unwrap(),
        vec![bob.clone()]
    );
    assert!(matches!(
        store.update_annotation_for_owner(
            &bob.annotation_id,
            AnnotationPatch::default(),
            Some("auth0|alice")
        ),
        Err(StoreError::NotFound(_))
    ));
    assert!(matches!(
        store.delete_annotation_for_owner(&bob.annotation_id, Some("auth0|alice")),
        Err(StoreError::NotFound(_))
    ));
    assert!(matches!(
        store.update_annotation_for_owner(
            &legacy.annotation_id,
            AnnotationPatch::default(),
            Some("auth0|alice")
        ),
        Err(StoreError::NotFound(_))
    ));
    store
        .update_annotation_for_owner(
            &alice.annotation_id,
            AnnotationPatch::default(),
            Some("auth0|alice"),
        )
        .unwrap();
    store
        .delete_annotation_for_owner(&alice.annotation_id, Some("auth0|alice"))
        .unwrap();
    assert!(
        store
            .list_annotations_for_owner(None, AnnotationSort::Created, Some("auth0|alice"))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn validates_utf16_offsets_and_rejects_foreign_spans_without_persisting() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let passage = write_passage(&mut store, "source", "Source", 1, "🔔 Attend.");
    let other = write_passage(&mut store, "other", "Other", 1, "Other.");
    for anchor in [
        AnnotationAnchor::Span {
            span_id: other.spans[0].span_id.clone(),
        },
        range(1, 3, "🔔 "),
        range(0, 1, "🔔"),
        range(3, 3, ""),
        range(5, 4, ""),
        range(3, 99, "Attend"),
        range(3, 9, "attend"),
    ] {
        let input = NewAnnotation {
            anchor,
            ..note_on(&passage, "A note")
        };
        assert!(matches!(
            store.create_annotation(input),
            Err(message_search::StoreError::InvalidAnchor(_))
        ));
    }
    assert!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap()
            .is_empty()
    );
    let saved = store
        .create_annotation(NewAnnotation {
            anchor: range(3, 9, "Attend"),
            ..note_on(&passage, "A valid note")
        })
        .unwrap();
    assert_eq!(saved.anchor, range(3, 9, "Attend"));
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        vec![saved]
    );
}

#[test]
fn rejects_creating_an_annotation_on_a_superseded_passage() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let original = write_passage(&mut store, "source", "Source", 1, "🔔 Attend.");
    let corrected = write_passage(&mut store, "source", "Source", 1, "🔔 Please attend.");

    assert_ne!(original.citation.passage_id, corrected.citation.passage_id);
    assert!(matches!(
        store.create_annotation(note_on(&original, "A stale note")),
        Err(message_search::StoreError::InvalidAnchor(_)),
    ));
    assert!(matches!(
        store.create_annotation(NewAnnotation {
            passage_id: "missing".into(),
            ..note_on(&original, "Unknown passage")
        }),
        Err(message_search::StoreError::NotFound(_)),
    ));
    assert!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap()
            .is_empty()
    );
    store
        .create_annotation(note_on(&corrected, "A current note"))
        .unwrap();
}

fn range(start: u32, end: u32, quote: &str) -> AnnotationAnchor {
    AnnotationAnchor::Range {
        start,
        end,
        quote: quote.into(),
    }
}

#[test]
fn enforces_note_and_highlight_content_rules() {
    let mut store = ReadStore::open(":memory:").unwrap();
    let passage = write_passage(&mut store, "source", "Source", 1, "Attend.");
    for (kind, body, color) in [
        (AnnotationKind::Note, Some(" \t "), None),
        (AnnotationKind::Note, None, None),
        (AnnotationKind::Note, Some("Body"), Some("#aAbBcC")),
        (AnnotationKind::Highlight, None, None),
        (AnnotationKind::Highlight, None, Some("#123")),
        (AnnotationKind::Highlight, None, Some("abcdef")),
        (AnnotationKind::Highlight, None, Some("#gggggg")),
        (AnnotationKind::Highlight, Some("Body"), Some("#aAbBcC")),
    ] {
        let input = NewAnnotation {
            kind,
            body: body.map(str::to_owned),
            color: color.map(str::to_owned),
            ..note_on(&passage, "Unused")
        };
        assert!(matches!(
            store.create_annotation(input),
            Err(message_search::StoreError::InvalidInput(_))
        ));
    }
    assert!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap()
            .is_empty()
    );
    let saved = store
        .create_annotation(NewAnnotation {
            kind: AnnotationKind::Highlight,
            body: None,
            color: Some("#aAbBcC".into()),
            ..note_on(&passage, "Unused")
        })
        .unwrap();
    assert_eq!(saved.color.as_deref(), Some("#aAbBcC"));
    assert_eq!(saved.body, None);
}

#[test]
fn patch_merges_fields_and_validates_result_before_writing() {
    use message_search::{AnnotationPatch, StoreError};

    let mut store = ReadStore::open(":memory:").unwrap();
    let passage = write_passage(&mut store, "source", "Source", 1, "🔔 Attend.");
    let saved = store.create_annotation(note_on(&passage, "Body")).unwrap();
    let updated = store
        .update_annotation(
            &saved.annotation_id,
            AnnotationPatch {
                anchor: Some(range(3, 9, "Attend")),
                ..Default::default()
            },
        )
        .unwrap();

    assert_eq!(updated.annotation_id, saved.annotation_id);
    assert_eq!(updated.passage_id, saved.passage_id);
    assert_eq!(updated.kind, saved.kind);
    assert_eq!(updated.body, saved.body);
    assert_eq!(updated.color, saved.color);
    assert_eq!(updated.created_at, saved.created_at);
    assert!(updated.updated_at > saved.updated_at);
    assert_eq!(updated.anchor, range(3, 9, "Attend"));

    for patch in [
        AnnotationPatch {
            body: Some(None),
            ..Default::default()
        },
        AnnotationPatch {
            color: Some(Some("#aAbBcC".into())),
            ..Default::default()
        },
    ] {
        assert!(matches!(
            store.update_annotation(&saved.annotation_id, patch),
            Err(StoreError::InvalidInput(_))
        ));
    }
    assert!(matches!(
        store.update_annotation(
            &saved.annotation_id,
            AnnotationPatch {
                anchor: Some(range(1, 9, "Attend")),
                body: Some(Some("Would change".into())),
                ..Default::default()
            }
        ),
        Err(StoreError::InvalidAnchor(_)),
    ));
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        vec![updated]
    );
}

#[test]
fn patch_preserves_historical_target_and_rejects_reanchoring_it() {
    use message_search::{AnnotationPatch, StoreError};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("annotations.sqlite");
    let mut store = ReadStore::open(&path).unwrap();
    let original = write_passage(&mut store, "source", "Source", 1, "🔔 Attend.");
    let saved = store
        .create_annotation(NewAnnotation {
            anchor: range(3, 9, "Attend"),
            ..note_on(&original, "Original")
        })
        .unwrap();
    let corrected = write_passage(&mut store, "source", "Source", 1, "🔔 Please attend.");
    drop(store);

    let mut store = ReadStore::open(path).unwrap();
    assert_eq!(store.passage(&saved.passage_id).unwrap(), Some(original));
    assert_eq!(
        store
            .list_annotations(Some(&saved.passage_id), AnnotationSort::Created)
            .unwrap(),
        vec![saved.clone()],
    );
    assert!(
        store
            .list_annotations(
                Some(&corrected.citation.passage_id),
                AnnotationSort::Created
            )
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        store.update_annotation(
            &saved.annotation_id,
            AnnotationPatch {
                anchor: Some(range(0, 2, "🔔")),
                ..Default::default()
            }
        ),
        Err(StoreError::InvalidAnchor(_)),
    ));
    let updated = store
        .update_annotation(
            &saved.annotation_id,
            AnnotationPatch {
                body: Some(Some("Edited after correction".into())),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(updated.body.as_deref(), Some("Edited after correction"));
    assert_eq!(updated.anchor, saved.anchor);
    assert_eq!(updated.passage_id, saved.passage_id);
    assert_eq!(updated.created_at, saved.created_at);
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        vec![updated]
    );
}

#[test]
fn deletes_by_id_without_disturbing_other_records() {
    use message_search::{AnnotationPatch, StoreError};

    let mut store = ReadStore::open(":memory:").unwrap();
    let first = write_passage(&mut store, "first", "First", 1, "First.");
    let second = write_passage(&mut store, "second", "Second", 1, "Second.");
    let removed = store.create_annotation(note_on(&first, "Remove")).unwrap();
    let preserved = store.create_annotation(note_on(&second, "Keep")).unwrap();

    store.delete_annotation(&removed.annotation_id).unwrap();
    assert!(
        store
            .list_annotations(Some(&first.citation.passage_id), AnnotationSort::Created)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .list_annotations(None, AnnotationSort::Created)
            .unwrap(),
        vec![preserved]
    );
    assert!(matches!(
        store.delete_annotation(&removed.annotation_id),
        Err(StoreError::NotFound(_)),
    ));
    assert!(matches!(
        store.update_annotation(&removed.annotation_id, AnnotationPatch::default()),
        Err(StoreError::NotFound(_)),
    ));
}
