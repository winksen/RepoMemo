//! A PDF is read as a person reads the page, whatever the order its program drew it in (V0.14.25 to V0.14.28).

#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
mod made_files;

use std::path::Path;

use made_files::{pdf_outlined, pdf_placed};
use repomemo_ingestion::extract_document_text;

type Text = (f64, f64, f64, &'static str);

fn read(pages: &[Vec<Text>]) -> String {
    extract_document_text(Path::new("made.pdf"), &pdf_placed(pages))
        .unwrap()
        .unwrap()
}

/// Two columns under a title, drawn line by line across the page as some programs do, with a line across the foot.
#[test]
fn two_columns_are_read_one_after_the_other() {
    let left = [
        "The lease starts on the first",
        "day of March and it runs for",
        "nine years, unless one of the",
        "parties ends it at the third",
        "or the sixth year.",
    ];
    let right = [
        "Rent is paid every quarter in",
        "advance, by bank transfer to",
        "the account that the landlord",
        "gives. A late payment bears",
        "interest from the due date.",
    ];
    let mut page: Vec<Text> = vec![(50.0, 780.0, 18.0, "Commercial lease of the northern warehouse")];
    for at in 0..5 {
        let y = 740.0 - 14.0 * at as f64;
        page.push((50.0, y, 11.0, left[at]));
        page.push((320.0, y, 11.0, right[at]));
    }
    page.push((
        50.0,
        640.0,
        11.0,
        "Both parties sign every page of this lease, and each of them keeps one original.",
    ));
    let text = read(&[page]);
    let expected = format!(
        "# Commercial lease of the northern warehouse\n\n{}\n\n{}\n\nBoth parties sign every page of this lease, and each of them keeps one original.",
        left.join("\n"),
        right.join("\n")
    );
    assert_eq!(text, expected);
}

/// A cell that is empty keeps its place, and one that goes on below its row stays in it.
#[test]
fn a_table_keeps_its_cells_under_their_header() {
    let page: Vec<Text> = vec![
        (50.0, 760.0, 11.0, "Sales of the year, in thousands of euros."),
        (50.0, 730.0, 11.0, "Region"),
        (180.0, 730.0, 11.0, "Quarter"),
        (300.0, 730.0, 11.0, "Sales"),
        (400.0, 730.0, 11.0, "Remark"),
        (50.0, 714.0, 11.0, "Moselle"),
        (180.0, 714.0, 11.0, "Q3"),
        (310.0, 714.0, 11.0, "412"),
        (400.0, 714.0, 11.0, "The best quarter"),
        (400.0, 700.0, 11.0, "since the start"),
        (50.0, 684.0, 11.0, "Meuse"),
        (310.0, 684.0, 11.0, "98"),
        (50.0, 640.0, 11.0, "The figures were checked by the accountant."),
    ];
    let expected = "Sales of the year, in thousands of euros.\n\nRegion | Quarter | Sales | Remark\n\
        Moselle | Q3 | 412 | The best quarter since the start\nMeuse |  | 98 |\n\nThe figures were checked by the accountant.";
    assert_eq!(read(&[page]), expected);
}

fn places(bytes: &[u8]) -> Vec<(String, String)> {
    let summary = serde_json::from_value(serde_json::json!({
        "id": "a", "workspace_id": "w", "source_id": "s", "source_name": "s", "artifact_type": "file", "title": "made.pdf",
        "path": "made.pdf", "content_hash": "h", "mime_type": null, "language": null, "size_bytes": 1,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z", "indexed_at": null
    }))
    .unwrap();
    let chunks = repomemo_indexer::index_artifact(&summary, bytes).unwrap().chunks;
    chunks
        .into_iter()
        .map(|chunk| (chunk.heading_path.unwrap(), chunk.text))
        .collect()
}

/// By the size of the letters without an outline, and by the outline where there is one.
#[test]
fn a_passage_names_its_chapter() {
    let pages: Vec<Vec<Text>> = vec![
        vec![
            (50.0, 780.0, 20.0, "Master agreement"),
            (50.0, 740.0, 14.0, "Termination"),
            (
                50.0,
                720.0,
                11.0,
                "Either party may end this agreement with three months of notice.",
            ),
            (50.0, 706.0, 11.0, "# is the sign for a number."),
        ],
        vec![
            (
                50.0,
                780.0,
                11.0,
                "The notice is sent by registered mail to the seat of the other party.",
            ),
            (50.0, 740.0, 14.0, "Liability"),
            (
                50.0,
                720.0,
                11.0,
                "Liability is limited to the fees that were paid in the last year.",
            ),
        ],
    ];
    let found = places(&pdf_placed(&pages));
    let headings: Vec<&str> = found.iter().map(|(place, _)| place.as_str()).collect();
    let expected = [
        "Page 1 > Master agreement > Termination",
        "Page 2 > Master agreement > Termination",
        "Page 2 > Master agreement > Liability",
    ];
    assert_eq!(headings, expected);
    assert!(found[0].1.contains("three months"));

    let found = places(&pdf_outlined(&pages, &[("Termination", 0), ("Liability", 1)]));
    let headings: Vec<&str> = found.iter().map(|(place, _)| place.as_str()).collect();
    assert_eq!(
        headings,
        [
            "Page 1",
            "Page 1 > Termination",
            "Page 2 > Termination",
            "Page 2 > Liability"
        ]
    );
}

/// The footer is kept once. A table's header on each page and totals that differ stay.
#[test]
fn a_footer_on_every_page_is_kept_once() {
    let page = |number: &'static str, total: &'static str, rows: [&'static str; 2]| -> Vec<Text> {
        vec![
            (50.0, 800.0, 11.0, total),
            (50.0, 770.0, 11.0, "Item"),
            (300.0, 770.0, 11.0, "Price"),
            (50.0, 754.0, 11.0, rows[0]),
            (300.0, 754.0, 11.0, "40"),
            (50.0, 738.0, 11.0, rows[1]),
            (300.0, 738.0, 11.0, "40"),
            (50.0, 40.0, 9.0, "Acme Logistics SAS"),
            (300.0, 40.0, 9.0, number),
        ]
    };
    let text = read(&[
        page("Page 1 of 3", "Total 12", ["Crate", "Pallet"]),
        page("Page 2 of 3", "Total 90", ["Strap", "Label"]),
        page("Page 3 of 3", "Total 7", ["Film", "Glove"]),
    ]);
    assert_eq!(text.matches("Acme").count(), 1, "{text}");
    assert_eq!(text.matches("Item | Price").count(), 3, "{text}");
    assert_eq!(text.matches("Total").count(), 3, "{text}");
}

#[test]
fn lines_drawn_out_of_order_are_put_in_order() {
    let text = read(&[vec![
        (50.0, 700.0, 11.0, "second line"),
        (120.0, 714.0, 11.0, "line"),
        (50.0, 714.0, 11.0, "The first"),
    ]]);
    assert_eq!(text, "The first line\nsecond line");
}
