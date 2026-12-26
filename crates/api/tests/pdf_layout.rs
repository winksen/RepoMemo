//! A PDF is read as a person reads the page, whatever the order its program drew it in (V0.14.25 to V0.14.28).

#[allow(dead_code)]
mod made_files;

use std::path::Path;

use made_files::pdf_placed;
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
        "Commercial lease of the northern warehouse\n\n{}\n\n{}\n\nBoth parties sign every page of this lease, and each of them keeps one original.",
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

#[test]
fn lines_drawn_out_of_order_are_put_in_order() {
    let text = read(&[vec![
        (50.0, 700.0, 11.0, "second line"),
        (120.0, 714.0, 11.0, "line"),
        (50.0, 714.0, 11.0, "The first"),
    ]]);
    assert_eq!(text, "The first line\nsecond line");
}
