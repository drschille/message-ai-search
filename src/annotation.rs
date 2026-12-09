//! Persistence for annotations attached to specific passage versions.

use chrono::{SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params, types::Type};
use uuid::Uuid;

use crate::{ReadStore, StoreError, reading::find_passage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationKind {
    Note,
    Highlight,
}

impl AnnotationKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Highlight => "highlight",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationAnchor {
    Span {
        span_id: String,
    },
    /// Half-open UTF-16 range within the canonical passage text.
    Range {
        start: u32,
        end: u32,
        quote: String,
    },
}

impl AnnotationAnchor {
    fn fields(&self) -> (Option<&str>, Option<u32>, Option<u32>, Option<&str>) {
        match self {
            Self::Span { span_id } => (Some(span_id), None, None, None),
            Self::Range { start, end, quote } => (None, Some(*start), Some(*end), Some(quote)),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationSort {
    #[default]
    Created,
    Sermon,
}

pub struct NewAnnotation {
    pub passage_id: String,
    pub anchor: AnnotationAnchor,
    pub kind: AnnotationKind,
    pub body: Option<String>,
    pub color: Option<String>,
}

/// Fields omitted from an update retain their stored values.
#[derive(Debug, Default)]
pub struct AnnotationPatch {
    pub anchor: Option<AnnotationAnchor>,
    /// `Some(None)` explicitly sets the body to null.
    pub body: Option<Option<String>>,
    /// `Some(None)` explicitly sets the color to null.
    pub color: Option<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    pub annotation_id: String,
    pub passage_id: String,
    pub anchor: AnnotationAnchor,
    pub kind: AnnotationKind,
    pub body: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl ReadStore {
    /// Assign every unowned legacy annotation to one Auth0 subject.
    pub fn assign_unowned_annotations(&mut self, subject: &str) -> Result<usize, StoreError> {
        if subject.trim().is_empty() {
            return Err(StoreError::InvalidInput("Auth0 subject must not be empty"));
        }
        Ok(self.db.execute(
            "UPDATE annotations SET owner_subject = ?1 WHERE owner_subject IS NULL",
            [subject],
        )?)
    }

    /// Create a local note or highlight.
    pub fn create_annotation(&mut self, input: NewAnnotation) -> Result<Annotation, StoreError> {
        self.create_annotation_for_owner(input, None)
    }

    pub fn create_annotation_for_owner(
        &mut self,
        input: NewAnnotation,
        owner_subject: Option<&str>,
    ) -> Result<Annotation, StoreError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        validate_content(input.kind, input.body.as_deref(), input.color.as_deref())?;
        validate_anchor(&tx, &input.passage_id, &input.anchor)?;
        let now = timestamp();
        let annotation = Annotation {
            annotation_id: Uuid::new_v4().to_string(),
            passage_id: input.passage_id,
            anchor: input.anchor,
            kind: input.kind,
            body: input.body,
            color: input.color,
            created_at: now.clone(),
            updated_at: now,
        };
        let (span_id, start, end, quote) = annotation.anchor.fields();
        tx.execute(
            "INSERT INTO annotations (
                id, passage_id, kind, span_id, start_offset, end_offset, quote, body, color,
                created_at, updated_at, owner_subject
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10, ?11)",
            params![
                annotation.annotation_id,
                annotation.passage_id,
                annotation.kind.as_str(),
                span_id,
                start,
                end,
                quote,
                annotation.body,
                annotation.color,
                annotation.created_at,
                owner_subject
            ],
        )?;
        tx.commit()?;
        Ok(annotation)
    }

    /// Merge editable fields and return the updated record.
    ///
    /// Content edits preserve historical anchors. Supplying a new anchor
    /// requires that the passage is still current.
    pub fn update_annotation(
        &mut self,
        annotation_id: &str,
        patch: AnnotationPatch,
    ) -> Result<Annotation, StoreError> {
        self.update_annotation_for_owner(annotation_id, patch, None)
    }

    pub fn update_annotation_for_owner(
        &mut self,
        annotation_id: &str,
        patch: AnnotationPatch,
        owner_subject: Option<&str>,
    ) -> Result<Annotation, StoreError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut record = tx
            .query_row(
                &format!(
                    "SELECT {ANNOTATION_COLUMNS} FROM annotations a
                         WHERE a.id = ?1 AND (?2 IS NULL OR a.owner_subject = ?2)"
                ),
                params![annotation_id, owner_subject],
                read_annotation,
            )
            .optional()?
            .ok_or(StoreError::NotFound("annotation not found"))?;

        if let Some(body) = patch.body {
            record.body = body;
        }
        if let Some(color) = patch.color {
            record.color = color;
        }
        validate_content(record.kind, record.body.as_deref(), record.color.as_deref())?;
        if let Some(anchor) = patch.anchor {
            validate_anchor(&tx, &record.passage_id, &anchor)?;
            record.anchor = anchor;
        }
        let (span_id, start, end, quote) = record.anchor.fields();
        record.updated_at = timestamp();
        tx.execute(
            "UPDATE annotations SET span_id = ?2, start_offset = ?3, end_offset = ?4,
                 quote = ?5, body = ?6, color = ?7, updated_at = ?8
             WHERE id = ?1 AND (?9 IS NULL OR owner_subject = ?9)",
            params![
                annotation_id,
                span_id,
                start,
                end,
                quote,
                record.body,
                record.color,
                record.updated_at,
                owner_subject
            ],
        )?;
        tx.commit()?;
        Ok(record)
    }

    /// Delete a saved record by ID.
    pub fn delete_annotation(&mut self, annotation_id: &str) -> Result<(), StoreError> {
        self.delete_annotation_for_owner(annotation_id, None)
    }

    pub fn delete_annotation_for_owner(
        &mut self,
        annotation_id: &str,
        owner_subject: Option<&str>,
    ) -> Result<(), StoreError> {
        let deleted = self.db.execute(
            "DELETE FROM annotations WHERE id = ?1 AND (?2 IS NULL OR owner_subject = ?2)",
            params![annotation_id, owner_subject],
        )?;
        if deleted == 0 {
            return Err(StoreError::NotFound("annotation not found"));
        }
        Ok(())
    }

    /// List saved records, optionally scoped to one passage version.
    pub fn list_annotations(
        &self,
        passage_id: Option<&str>,
        sort: AnnotationSort,
    ) -> Result<Vec<Annotation>, StoreError> {
        self.list_annotations_for_owner(passage_id, sort, None)
    }

    pub fn list_annotations_for_owner(
        &self,
        passage_id: Option<&str>,
        sort: AnnotationSort,
        owner_subject: Option<&str>,
    ) -> Result<Vec<Annotation>, StoreError> {
        match sort {
            AnnotationSort::Created => {
                list_sorted(&self.db, passage_id, owner_subject, "a.created_at, a.id")
            }
            AnnotationSort::Sermon => list_sorted(
                &self.db,
                passage_id,
                owner_subject,
                "pv.title, pv.passage_number, a.created_at, a.id",
            ),
        }
    }
}

const ANNOTATION_COLUMNS: &str =
    "a.id, a.passage_id, a.kind, a.span_id, a.start_offset, a.end_offset, a.quote,
     a.body, a.color, a.created_at, a.updated_at";

fn list_sorted(
    db: &Connection,
    passage_id: Option<&str>,
    owner_subject: Option<&str>,
    order: &str,
) -> Result<Vec<Annotation>, StoreError> {
    let mut query = db.prepare_cached(&format!(
        "SELECT {ANNOTATION_COLUMNS} FROM annotations a
         JOIN passage_versions pv ON pv.id = a.passage_id
         WHERE (?1 IS NULL OR a.owner_subject = ?1)
           AND (?2 IS NULL OR a.passage_id = ?2)
         ORDER BY {order}",
    ))?;
    let records = query.query_map(params![owner_subject, passage_id], read_annotation)?;
    Ok(records.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn read_annotation(row: &Row<'_>) -> rusqlite::Result<Annotation> {
    let kind = match row.get_ref(2)?.as_str()? {
        "note" => AnnotationKind::Note,
        "highlight" => AnnotationKind::Highlight,
        _ => {
            return Err(rusqlite::Error::InvalidColumnType(
                2,
                "kind".into(),
                Type::Text,
            ));
        }
    };
    let anchor = match row.get(3)? {
        Some(span_id) => AnnotationAnchor::Span { span_id },
        None => AnnotationAnchor::Range {
            start: row.get(4)?,
            end: row.get(5)?,
            quote: row.get(6)?,
        },
    };
    Ok(Annotation {
        annotation_id: row.get(0)?,
        passage_id: row.get(1)?,
        anchor,
        kind,
        body: row.get(7)?,
        color: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

fn validate_content(
    kind: AnnotationKind,
    body: Option<&str>,
    color: Option<&str>,
) -> Result<(), StoreError> {
    match kind {
        AnnotationKind::Note
            if body.is_some_and(|text| !text.trim().is_empty()) && color.is_none() =>
        {
            Ok(())
        }
        AnnotationKind::Highlight if body.is_none() && color.is_some_and(is_rgb_color) => Ok(()),
        AnnotationKind::Note => Err(StoreError::InvalidInput(
            "a note requires a nonblank body and null color",
        )),
        AnnotationKind::Highlight => Err(StoreError::InvalidInput(
            "a highlight requires null body and a #RRGGBB color",
        )),
    }
}

fn is_rgb_color(color: &str) -> bool {
    color.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
    })
}

fn validate_anchor(
    db: &Connection,
    passage_id: &str,
    anchor: &AnnotationAnchor,
) -> Result<(), StoreError> {
    let passage = find_passage(db, passage_id)?.ok_or(StoreError::NotFound("passage not found"))?;
    let current: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM logical_passages
                        WHERE id = (SELECT logical_id FROM passage_versions WHERE id = ?1)
                          AND current_version_id = ?1)",
        [passage_id],
        |row| row.get(0),
    )?;
    if !current {
        return Err(StoreError::InvalidAnchor("passage is no longer current"));
    }
    match anchor {
        AnnotationAnchor::Span { span_id } => {
            if !passage.spans.iter().any(|span| &span.span_id == span_id) {
                return Err(StoreError::InvalidAnchor(
                    "span does not belong to the passage",
                ));
            }
        }
        AnnotationAnchor::Range { start, end, quote } => {
            let slice = utf16_range(&passage.text, *start, *end).ok_or(
                StoreError::InvalidAnchor("range must be nonempty and on UTF-16 scalar boundaries"),
            )?;
            if slice != quote {
                return Err(StoreError::InvalidAnchor(
                    "quote differs from the passage text",
                ));
            }
        }
    }
    Ok(())
}

fn utf16_range(text: &str, start: u32, end: u32) -> Option<&str> {
    if start >= end {
        return None;
    }
    let start = utf16_boundary(text, start as usize)?;
    let end = utf16_boundary(text, end as usize)?;
    text.get(start..end)
}

fn utf16_boundary(text: &str, target: usize) -> Option<usize> {
    let mut units = 0;
    for (offset, scalar) in text.char_indices() {
        if units == target {
            return Some(offset);
        }
        units += scalar.len_utf16();
        if units > target {
            return None;
        }
    }
    (units == target).then_some(text.len())
}

fn timestamp() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true)
}
