//! The text each reader gives for one hard file of its format (V0.14.8), kept in `extraction/`. A reader that loses a table, a
//! heading or a note changes that text and fails here. After a change that is meant, run it once with
//! `REPOMEMO_EXTRACTION=write` and read the difference before committing it.

#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
mod made_files;

use made_files::{pdf, stored_zip};
use repomemo_ingestion::{extract_document_text, read_document};
use std::path::Path;

/// An archive of these parts.
fn archive(parts: &[(&str, &str)]) -> Vec<u8> {
    let parts: Vec<_> = parts
        .iter()
        .map(|(name, text)| (name.to_string(), text.to_string()))
        .collect();
    stored_zip(&parts)
}

/// Headings, a numbered and a nested list, a table with a merged and an empty cell, a tab, a line break, a link, a deleted and an
/// inserted run, and a footnote.
fn word() -> Vec<u8> {
    let paragraph = |properties: &str, text: &str| {
        format!("<w:p><w:pPr>{properties}</w:pPr><w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>")
    };
    let style = |name: &str| format!("<w:pStyle w:val=\"{name}\"/>");
    let list = |level: u8| format!("<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"1\"/></w:numPr>");
    let cell =
        |properties: &str, text: &str| format!("<w:tc><w:tcPr>{properties}</w:tcPr>{}</w:tc>", paragraph("", text));
    let body = [
        paragraph(&style("Title"), "Supply agreement"),
        paragraph(&style("Heading1"), "Terms &amp; prices"),
        "<w:p><w:r><w:t>Signed by</w:t><w:tab/><w:t>Ada</w:t><w:br/><w:t>in Metz</w:t></w:r><w:r><w:footnoteReference w:id=\"2\"/></w:r></w:p>".to_owned(),
        paragraph(&list(0), "Delivery"),
        paragraph(&list(1), "Within ten days"),
        paragraph(&style("Heading2"), "Price list"),
        format!(
            "<w:tbl><w:tr>{}{}{}</w:tr><w:tr>{}{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>",
            cell("", "Item"), cell("", "Price"), cell("", "Note"),
            cell("", "Crate"), cell("", "40 €"), cell("", ""),
            cell("<w:gridSpan w:val=\"2\"/>", "Total"), cell("", "40 €"),
        ),
        "<w:p><w:r><w:t xml:space=\"preserve\">Valid for </w:t></w:r><w:commentRangeStart w:id=\"4\"/><w:del><w:r><w:delText>one year</w:delText></w:r></w:del><w:ins><w:r><w:t>two years</w:t></w:r></w:ins><w:commentRangeEnd w:id=\"4\"/></w:p>".to_owned(),
        "<w:p><w:hyperlink r:id=\"rId9\"><w:r><w:t>The full terms</w:t></w:r></w:hyperlink></w:p>".to_owned(),
    ]
    .concat();
    archive(&[
        ("word/document.xml", &format!("<w:document><w:body>{body}</w:body></w:document>")),
        (
            "word/comments.xml",
            "<w:comments><w:comment w:id=\"4\" w:author=\"Ada\"><w:p><w:r><w:t>Is one year enough?</w:t></w:r></w:p></w:comment></w:comments>",
        ),
        (
            "word/footnotes.xml",
            "<w:footnotes><w:footnote w:id=\"2\"><w:p><w:r><w:t>Notary: Grace</w:t></w:r></w:p></w:footnote></w:footnotes>",
        ),
    ])
}

/// Two sheets, one of them hidden, with a date, a percentage, a formula and its value, a truth, an error, a skipped column and a
/// skipped row, and rich text.
fn excel() -> Vec<u8> {
    archive(&[
        (
            "xl/workbook.xml",
            "<workbook><sheets><sheet name=\"Q3 &amp; Q4\" sheetId=\"1\" r:id=\"rId1\"/><sheet name=\"Rates\" sheetId=\"2\" state=\"hidden\" r:id=\"rId2\"/></sheets><definedNames><definedName name=\"_xlnm.Print_Area\" localSheetId=\"0\">Rates!$A$1</definedName><definedName name=\"TotalRevenue\">'Q3 &amp; Q4'!$D$2</definedName><definedName name=\"Regions\">'Q3 &amp; Q4'!$A$2:$A$5</definedName><definedName name=\"VatRate\">0.2</definedName></definedNames></workbook>",
        ),
        (
            "xl/_rels/workbook.xml.rels",
            "<Relationships><Relationship Id=\"rId1\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Target=\"worksheets/sheet2.xml\"/></Relationships>",
        ),
        (
            "xl/sharedStrings.xml",
            "<sst><si><t>Region</t></si><si><r><t>Mo</t></r><r><t>selle</t></r></si></sst>",
        ),
        (
            "xl/styles.xml",
            "<styleSheet><numFmts count=\"2\"><numFmt numFmtId=\"164\" formatCode=\"[$-40C]d mmmm yyyy;@\"/><numFmt numFmtId=\"165\" formatCode=\"#,##0.00\\ &quot;€&quot;\"/></numFmts><cellXfs count=\"5\"><xf numFmtId=\"0\"/><xf numFmtId=\"14\"/><xf numFmtId=\"9\"/><xf numFmtId=\"164\"/><xf numFmtId=\"165\"/></cellXfs></styleSheet>",
        ),
        (
            "xl/worksheets/sheet1.xml",
            "<worksheet><sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"B1\" t=\"inlineStr\"><is><t>Closed</t></is></c><c r=\"C1\" t=\"inlineStr\"><is><t>Growth</t></is></c><c r=\"D1\" t=\"inlineStr\"><is><t>Sum</t></is></c></row><row r=\"2\"><c r=\"A2\" t=\"s\"><v>1</v></c><c r=\"B2\" s=\"1\"><v>45000</v></c><c r=\"C2\" s=\"2\"><v>0.12</v></c><c r=\"D2\"><f>SUM(E2:E9)</f><v>1250.5</v></c></row><row r=\"5\" hidden=\"1\"><c r=\"A5\" t=\"b\"><v>1</v></c><c r=\"B5\" s=\"3\"><v>45352</v></c><c r=\"C5\" s=\"4\"><v>99.5</v></c><c r=\"D5\" t=\"e\"><v>#DIV/0!</v></c></row></sheetData></worksheet>",
        ),
        (
            "xl/worksheets/sheet2.xml",
            "<worksheet><sheetData><row r=\"1\"><c r=\"A1\"><v>1.08</v></c></row></sheetData></worksheet>",
        ),
    ])
}

/// Two slides: a title, bullets at two levels, a table, a group of shapes and the notes; and one without a title.
fn slides() -> Vec<u8> {
    let shape = |kind: &str, text: &str| {
        format!("<p:sp><p:nvSpPr><p:nvPr>{kind}</p:nvPr></p:nvSpPr><p:txBody>{text}</p:txBody></p:sp>")
    };
    let line = |text: &str| format!("<a:p><a:r><a:t>{text}</a:t></a:r></a:p>");
    let cell = |text: &str| format!("<a:tc><a:txBody>{}</a:txBody></a:tc>", line(text));
    let placed = |x: u32, y: u32, text: &str| {
        format!(
            "<p:sp><p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/></a:xfrm></p:spPr><p:txBody>{}</p:txBody></p:sp>",
            line(text)
        )
    };
    let slide = |shapes: &str| format!("<p:sld><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:sld>");
    let first = [
        shape("<p:ph type=\"title\"/>", &line("Roll-out")),
        shape("<p:ph type=\"body\"/>", &format!("{}<a:p><a:pPr lvl=\"1\"/><a:r><a:t>Metz first</a:t></a:r></a:p>", line("Two sites"))),
        format!(
            "<p:graphicFrame><a:graphic><a:graphicData><a:tbl><a:tr>{}{}</a:tr><a:tr>{}{}</a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>",
            cell("Site"), cell("Start"), cell("Metz"), cell("March")
        ),
        format!("<p:grpSp>{}</p:grpSp>", shape("", &line("Risk: badges"))),
    ]
    .concat();
    archive(&[
        ("ppt/slides/slide1.xml", &slide(&first)),
        (
            "ppt/slides/slide2.xml",
            &slide(&format!(
                "{}{}{}",
                placed(9_000_000, 3_010_000, "Second on the right"),
                placed(500_000, 6_000_000, "Last at the foot"),
                placed(500_000, 3_000_000, "First on the left"),
            )),
        ),
        ("ppt/slides/slide3.xml", &slide(&shape("<p:ph type=\"title\"/>", &line("Shown first")))),
        (
            "ppt/presentation.xml",
            "<p:presentation><p:sldIdLst><p:sldId id=\"258\" r:id=\"rId4\"/><p:sldId id=\"256\" r:id=\"rId2\"/><p:sldId id=\"257\" r:id=\"rId3\"/></p:sldIdLst></p:presentation>",
        ),
        (
            "ppt/_rels/presentation.xml.rels",
            "<Relationships><Relationship Id=\"rId2\" Target=\"slides/slide1.xml\"/><Relationship Id=\"rId3\" Target=\"slides/slide2.xml\"/><Relationship Id=\"rId4\" Target=\"slides/slide3.xml\"/></Relationships>",
        ),
        (
            "ppt/slides/_rels/slide1.xml.rels",
            "<Relationships><Relationship Id=\"rId1\" Target=\"../notesSlides/notesSlide7.xml\"/></Relationships>",
        ),
        (
            "ppt/notesSlides/notesSlide7.xml",
            &format!(
                "<p:notes><p:cSld><p:spTree>{}</p:spTree></p:cSld></p:notes>",
                shape("<p:ph type=\"body\"/>", &line("Name the site leads"))
            ),
        ),
    ])
}

/// A message in HTML and in plain text, with a coded subject and an attachment.
fn email() -> Vec<u8> {
    "From: Ada Lovelace <ada@example.com>\r\nTo: grace@example.com\r\nCc: \"Hopper, G.\" <hopper@example.com>\r\nSubject: =?UTF-8?Q?R=C3=A9union_de_mars?=\r\nDate: Tue, 14 Mar 2023 10:00:00 +0000\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"m\"\r\n\r\n--m\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<h1>Agenda</h1><ul><li>Budget</li><li>Travel &amp; visas</li></ul><table><tr><td>Metz</td><td>10:00</td></tr></table><p>Bring <b>badges</b>.</p>\r\n--m\r\nContent-Type: text/csv; name=\"rooms.csv\"\r\nContent-Disposition: attachment; filename=\"rooms.csv\"\r\n\r\nroom,seats\r\n--m--\r\n"
        .as_bytes()
        .to_vec()
}

fn onenote() -> Vec<u8> {
    let mut bytes = vec![0xde, 0xad, 0xbe, 0xef];
    for text in ["Site visit notes", "Dock 4 is closed on Mondays"] {
        bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        bytes.extend([0, 0, 0x01, 0x00]);
    }
    bytes
}

#[test]
fn a_hard_file_of_each_format_gives_the_text_it_always_gave() {
    let brief = pdf(&["Safety brief. Helmets are worn on the dock at all times, by staff and by visitors, whatever the length of the visit.", "Exits: north and east."]);
    let files = [
        ("agreement.docx", word()),
        ("figures.xlsx", excel()),
        ("roll-out.pptx", slides()),
        ("brief.pdf", brief),
        ("meeting.eml", email()),
        ("visit.one", onenote()),
    ];
    let mut changed = Vec::new();
    for (name, bytes) in files {
        let text = extract_document_text(Path::new(name), &bytes).unwrap().unwrap();
        // The page breaks of a PDF are written out, so that the kept text can be read.
        let text = text.replace('\u{c}', "[page break]") + "\n";
        let path = format!("{}/tests/extraction/{name}.txt", env!("CARGO_MANIFEST_DIR"));
        if std::env::var("REPOMEMO_EXTRACTION").as_deref() == Ok("write") {
            std::fs::write(path, text).unwrap();
        } else {
            let kept = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
            if kept != text {
                changed.push(format!("{name} was read as:\n{kept}\nand is now:\n{text}"));
            }
        }
    }
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

/// A long table is cut in passages that all start with its header (V0.14.30).
#[test]
fn each_passage_of_a_table_has_its_header() {
    let cell = |text: &str| format!("<w:tc><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>");
    let row = |at: usize| {
        format!(
            "<w:tr>{}{}</w:tr>",
            cell(&format!("Supplier number {at}")),
            cell("Paid in thirty days")
        )
    };
    let rows: String = (0..120).map(row).collect();
    let table = format!("<w:tbl><w:tr>{}{}</w:tr>{rows}</w:tbl>", cell("Name"), cell("Terms"));
    let file = archive(&[(
        "word/document.xml",
        &format!("<w:document><w:body>{table}</w:body></w:document>"),
    )]);
    let summary = serde_json::from_value(serde_json::json!({
        "id": "a", "workspace_id": "w", "source_id": "s", "source_name": "s", "artifact_type": "file", "title": "terms.docx",
        "path": "terms.docx", "content_hash": "h", "mime_type": null, "language": null, "size_bytes": 1,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z", "indexed_at": null
    }))
    .unwrap();
    let chunks = repomemo_indexer::index_artifact(&summary, &file).unwrap().chunks;
    assert!(chunks.len() > 2);
    assert!(chunks
        .iter()
        .all(|chunk| chunk.text.starts_with("Name | Terms\nSupplier")));
    let count: usize = chunks.iter().map(|chunk| chunk.text.matches("Supplier").count()).sum();
    assert_eq!(count, 120);
}

/// V0.14.16: a file cut at a limit says where, and one read whole says how much it holds.
#[test]
fn a_reading_says_how_much_was_read_and_what_was_left_out() {
    let workbook = |sheets: usize, rows: &str| {
        let names: String = (1..=sheets)
            .map(|n| format!("<sheet name=\"S{n}\" sheetId=\"{n}\" r:id=\"r\"/>"))
            .collect();
        made_files::stored_zip(&[
            (
                "xl/workbook.xml".to_owned(),
                format!("<workbook><sheets>{names}</sheets></workbook>"),
            ),
            (
                "xl/_rels/workbook.xml.rels".to_owned(),
                "<Relationships><Relationship Id=\"r\" Target=\"worksheets/sheet1.xml\"/></Relationships>".to_owned(),
            ),
            (
                "xl/worksheets/sheet1.xml".to_owned(),
                format!("<worksheet><sheetData>{rows}</sheetData></worksheet>"),
            ),
        ])
    };
    let read = |name: &str, bytes: &[u8]| read_document(Path::new(name), bytes).unwrap().unwrap().reading;
    let small = "<row r=\"1\"><c r=\"A1\"><v>7</v></c></row>";

    let whole = read("small.xlsx", &workbook(1, small));
    assert_eq!((whole.sheets, whole.rows, whole.left_out.len()), (Some(1), Some(1), 0));
    assert_eq!(
        read("many.xlsx", &workbook(51, small)).left_out,
        ["Sheets after the first 50 of 51 were not read."]
    );

    let long = "x".repeat(2_001);
    let cut = format!(
        "<row r=\"1\"><c r=\"A1\" t=\"str\"><v>{long}</v></c><c r=\"IX1\"><v>7</v></c></row><row r=\"50001\"><c r=\"A50001\"><v>9</v></c></row>"
    );
    assert_eq!(
        read("cut.xlsx", &workbook(1, &cut)).left_out,
        [
            "Sheet S1: rows after the first 50,000 of 50,001 were not read.",
            "Sheet S1: columns after the first 256 of 258 were not read.",
            "Sheet S1: long cells were read up to 2,000 characters (1 cut).",
        ]
    );
    let rows: String = (1..=6_700)
        .map(|n| {
            format!(
                "<row r=\"{n}\"><c r=\"A{n}\" t=\"str\"><v>{0}</v></c></row>",
                "y".repeat(1_900)
            )
        })
        .collect();
    let capped = read("long.xlsx", &workbook(1, &rows));
    assert_eq!(capped.characters, 12_582_912);
    assert_eq!(
        capped.left_out,
        ["The text after its first 12,582,912 characters was not read."]
    );

    let scan = read("scan.pdf", &made_files::pdf(&["Signed in Lyon", ""]));
    assert_eq!(scan.pages, Some(2));
    assert_eq!(
        scan.left_out,
        ["1 of 2 pages hold no text that can be read, as in a scan: page 2."]
    );
}

#[test]
fn a_damaged_page_or_slide_costs_only_itself() {
    let long = |word: &str| format!("{word} is written on this page, with enough words around it to be read as text.");
    let mut document = pdf_extract::Document::load_mem(&pdf(&[&long("One"), &long("Two"), &long("Three")])).unwrap();
    let second = document.get_pages()[&2];
    // The page's fonts are gone, so its letters have no meaning.
    let resources = pdf_extract::Dictionary::new();
    document.get_dictionary_mut(second).unwrap().set("Resources", resources);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    let read = read_document(Path::new("long.pdf"), &bytes).unwrap().unwrap();
    assert!(read.text.contains("One is written") && read.text.contains("Three is written"));
    assert_eq!(
        read.reading.left_out,
        ["1 of 3 pages are damaged and could not be read: page 2."]
    );
    assert_eq!(read.reading.pages, Some(3));

    let slide = |text: &str| {
        format!("<p:sld><p:sp><p:txBody><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp></p:sld>")
    };
    let bytes = archive(&[
        ("ppt/slides/slide1.xml", &slide("Budget")),
        ("ppt/slides/slide2.xml", "<p:sld><p:sp></p:wrong>"),
        ("ppt/slides/slide3.xml", &slide("Staff")),
    ]);
    let read = read_document(Path::new("plan.pptx"), &bytes).unwrap().unwrap();
    assert!(read.text.contains("Budget") && read.text.contains("Staff"));
    assert!(
        read.reading.left_out[0].starts_with("Slide 2 was not read"),
        "{:?}",
        read.reading.left_out
    );
}
