//! Each format that RepoMemo reads (V0.14.42 and after): a file is uploaded, previewed, and found by a word only it holds.

use std::path::Path;

use repomemo_api::RepoMemoCore;
use repomemo_domain::{ArtifactType, Chunk, DocumentPreview, SearchRequest};
use repomemo_ingestion::document_preview;

/// Uploads and indexes a file beside another one, looks for `word`, and gives the passages of the file and its preview.
async fn read(name: &str, bytes: &[u8], word: &str) -> (Vec<Chunk>, DocumentPreview) {
    let directory = std::env::temp_dir().join(format!("repomemo-format-{name}-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Formats".to_owned()).await.unwrap().id;
    let mut chunks = Vec::new();
    for (name, bytes) in [("other.txt", &b"Nothing of interest."[..]), (name, bytes)] {
        let upload = core.import_upload(workspace.clone(), name.to_owned(), bytes.to_vec(), None);
        let file = upload.await.unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        chunks = core.get_artifact(file.id).await.unwrap().chunks;
    }
    let request = SearchRequest {
        workspace_id: workspace,
        query: word.to_owned(),
        ..Default::default()
    };
    let found = core.search_workspace(request).await.unwrap();
    assert_eq!(
        found.first().map(|hit| hit.path.as_str()),
        Some(name),
        "{word}: {chunks:?}"
    );
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
    (chunks, document_preview(Path::new(name), bytes))
}

#[tokio::test]
async fn csv_and_tsv_are_tables() {
    // Windows-1252, a semicolon as in a French Excel, and a cell of two lines that holds the separator.
    let french = "Ville;Coût\r\nMetz;40\r\n\"Vandœuvre; sud\r\ngare\";1 200\r\n";
    let french: Vec<u8> = french
        .chars()
        .map(|letter| if letter == 'œ' { 0x9c } else { letter as u8 })
        .collect();
    let (chunks, preview) = read("sites.csv", &french, "Vandœuvre").await;
    assert!(chunks[0].text.contains("Ville: Metz; Coût: 40"), "{}", chunks[0].text);
    let DocumentPreview::Sheets { sheets, .. } = preview else {
        panic!("{preview:?}")
    };
    assert_eq!(sheets[0].name, "sites");
    assert_eq!(sheets[0].rows[2], ["Vandœuvre; sud\ngare", "1 200"]);

    let rows: String = (1..=300).map(|n| format!("Crate {n}, large\tHall {n}\n")).collect();
    let (chunks, _) = read("stock.tsv", format!("Item\tPlace\n{rows}").as_bytes(), "\"Hall 287\"").await;
    assert!(chunks.len() > 2 && chunks.iter().all(|chunk| chunk.text.contains("Item | Place")));
    assert!(chunks
        .iter()
        .any(|chunk| chunk.text.contains("Item: Crate 287, large; Place: Hall 287")));
}

#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
mod made_files;

fn open_document(body: &str) -> Vec<u8> {
    let content = format!("<office:document-content><office:body>{body}</office:body></office:document-content>");
    let meta =
        "<office:document-meta><office:meta><dc:title>Harbour plan</dc:title></office:meta></office:document-meta>";
    made_files::stored_zip(&[
        ("content.xml".to_owned(), content),
        ("meta.xml".to_owned(), meta.to_owned()),
    ])
}

#[tokio::test]
async fn open_document_text_keeps_its_headings_lists_and_tables() {
    let filler = "The harbour is open every day of the year. ".repeat(20);
    let file = open_document(&format!(
        "<office:text><text:tracked-changes><text:p>Removed words</text:p></text:tracked-changes>\
         <text:h text:outline-level=\"1\">Harbour</text:h><text:p>{filler}</text:p>\
         <text:h text:outline-level=\"2\">Cranes</text:h><text:p>Two<text:s/>cranes &amp; a winch<text:note><text:note-citation>1\
         </text:note-citation><text:note-body><text:p>Since May</text:p></text:note-body></text:note>.</text:p>\
         <text:list><text:list-item><text:p>Oil them</text:p><text:list><text:list-item><text:p>Weekly</text:p></text:list-item>\
         </text:list></text:list-item></text:list>\
         <table:table><table:table-row><table:table-cell><text:p>Crane</text:p></table:table-cell><table:table-cell><text:p>Load</text:p>\
         </table:table-cell></table:table-row><table:table-row><table:table-cell><text:p>Goliath</text:p></table:table-cell>\
         <table:table-cell><text:p>90 t</text:p></table:table-cell></table:table-row></table:table></office:text>"
    ));
    let (chunks, preview) = read("harbour.odt", &file, "Goliath").await;
    let cranes = chunks.iter().find(|chunk| chunk.text.contains("Goliath")).unwrap();
    assert_eq!(cranes.heading_path.as_deref(), Some("Harbour > Cranes"));
    let lines = "Two cranes & a winch (Since May).\n- Oil them\n  - Weekly\nCrane | Load\nGoliath | 90 t";
    let DocumentPreview::Text { text, .. } = preview else {
        panic!("{preview:?}")
    };
    assert!(text.ends_with(&format!("Cranes\n{lines}")), "{text}");
}

#[tokio::test]
async fn open_document_slides_are_read_like_powerpoint() {
    let page = |title: &str, text: &str, notes: &str| {
        format!(
            "<draw:page><draw:frame presentation:class=\"title\"><draw:text-box><text:p>{title}</text:p></draw:text-box></draw:frame>\
             <draw:frame presentation:class=\"outline\"><draw:text-box><text:p>{text}</text:p></draw:text-box></draw:frame>\
             <presentation:notes><draw:frame presentation:class=\"notes\"><draw:text-box><text:p>{notes}</text:p></draw:text-box>\
             </draw:frame></presentation:notes></draw:page>"
        )
    };
    let pages = [
        page("Budget", "Ninety euros", "Ask Ada"),
        page("Staff", "Four divers", ""),
    ]
    .concat();
    let file = open_document(&format!("<office:presentation>{pages}</office:presentation>"));
    let (chunks, preview) = read("plan.odp", &file, "divers").await;
    assert_eq!(chunks[1].heading_path.as_deref(), Some("Slide 2: Staff"));
    let DocumentPreview::Slides { slides, .. } = preview else {
        panic!("{preview:?}")
    };
    assert_eq!(
        (slides[0].title.as_deref(), slides[0].notes.as_deref()),
        (Some("Budget"), Some("Ask Ada"))
    );
    assert_eq!(slides[0].text, ["Ninety euros"]);
}

#[tokio::test]
async fn an_open_document_workbook_is_read_like_excel() {
    let cell = |text: &str| {
        format!("<table:table-cell office:value-type=\"string\"><text:p>{text}</text:p></table:table-cell>")
    };
    let number =
        "<table:table-cell office:value-type=\"float\" office:value=\"90\"><text:p>90</text:p></table:table-cell>";
    let body = format!(
        "<office:spreadsheet><table:table table:name=\"Cranes\"><table:table-row>{}{}</table:table-row>\
         <table:table-row>{}{number}</table:table-row></table:table></office:spreadsheet>",
        cell("Name"),
        cell("Load"),
        cell("Goliath")
    );
    let spaces = ["office", "table", "text"]
        .map(|name| format!("xmlns:{name}=\"urn:oasis:names:tc:opendocument:xmlns:{name}:1.0\""))
        .join(" ");
    let content =
        format!("<office:document-content {spaces}><office:body>{body}</office:body></office:document-content>");
    let file = made_files::stored_zip(&[
        (
            "mimetype".to_owned(),
            "application/vnd.oasis.opendocument.spreadsheet".to_owned(),
        ),
        ("META-INF/manifest.xml".to_owned(), "<manifest:manifest/>".to_owned()),
        ("content.xml".to_owned(), content),
    ]);
    let (chunks, preview) = read("cranes.ods", &file, "Goliath").await;
    assert_eq!(chunks[0].heading_path.as_deref(), Some("Cranes"));
    assert!(chunks[0].text.contains("Name: Goliath; Load: 90"), "{}", chunks[0].text);
    assert!(
        matches!(preview, DocumentPreview::Sheets { total_sheets: 1, .. }),
        "{preview:?}"
    );
}

#[tokio::test]
async fn rich_text_is_read_without_its_marks() {
    let filler = "The harbour is open every day of the year. ".repeat(40);
    let file = format!(
        "{{\\rtf1\\ansi\\ansicpg1252\\uc1{{\\fonttbl{{\\f0 Times New Roman;}}}}\
         {{\\stylesheet{{\\s0 Normal;}}{{\\s1\\outlinelevel0 heading 1;}}{{\\s2\\outlinelevel1 heading 2;}}}}\
         {{\\info{{\\title Hidden}}}}{{\\header Company name\\par}}\
         \\pard\\s1 Port\\par\\pard {filler}\\par\\pard\\s2 Gr\\'fbbes\\par\r\n\
         \\pard Le co\\'fbt : 90 \\u8364? \\u-10179?\\u-8704? {{\\*\\hidden no}}{{\\b et \\{{plus\\}}}}{{\\footnote Hors taxes}}.\\par\
         {{\\listtext \\bullet\\tab}}Graisser\\par\
         \\trowd\\pard\\intbl Grue\\cell Charge\\cell\\row\\pard\\intbl Goliath\\cell 90 t\\cell\\row\\pard Fin}}"
    );
    let (chunks, preview) = read("port.rtf", file.as_bytes(), "Goliath").await;
    let cranes = chunks.iter().find(|chunk| chunk.text.contains("Goliath")).unwrap();
    assert_eq!(cranes.heading_path.as_deref(), Some("Port > Grûbes"));
    let DocumentPreview::Text { text, .. } = preview else {
        panic!("{preview:?}")
    };
    let lines = "Le coût : 90 € 😀 et {plus} (Hors taxes).\n- Graisser\nGrue | Charge\nGoliath | 90 t\nFin";
    assert!(text.starts_with("Port\nThe harbour"), "{text}");
    assert!(text.ends_with(&format!("Grûbes\n{lines}")), "{text}");
}

/// The text a file is shown as.
fn shown(preview: DocumentPreview) -> String {
    match preview {
        DocumentPreview::Text { text, .. } => text,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_book_is_read_chapter_by_chapter() {
    let filler = "The harbour is open every day of the year. ".repeat(60);
    let entry = |name: &str, text: &str| (name.to_owned(), text.to_owned());
    let file = made_files::stored_zip(&[
        entry("META-INF/container.xml", "<container><rootfiles><rootfile full-path=\"OPS/book.opf\"/></rootfiles></container>"),
        entry(
            "OPS/book.opf",
            "<package><manifest><item id=\"two\" href=\"text/two.xhtml\"/><item id=\"one\" href=\"text/one.xhtml\"/>\
             <item id=\"gone\" href=\"text/gone.xhtml\"/></manifest>\
             <spine><itemref idref=\"one\"/><itemref idref=\"two\"/><itemref idref=\"gone\"/></spine></package>",
        ),
        entry(
            "OPS/text/two.xhtml",
            "<html><head><title>Cranes</title><style>p{}</style></head><body><p>Goliath lifts<br/>90&nbsp;t &#8212; no more.</p>\
             <ul><li><p>Oil</p></li><li>Paint</li></ul><table><tr><th>Name</th><th>Load</th></tr><tr><td>Goliath</td><td>90</td>\
             </tr></table></body></html>",
        ),
        entry("OPS/text/one.xhtml", &format!("<html><body><nav><p>Menu</p></nav><h1>The <i>harbour</i></h1><p>{filler}</p></body></html>")),
    ]);
    let (chunks, preview) = read("port.epub", &file, "Goliath").await;
    let last = chunks.last().unwrap();
    assert_eq!(last.heading_path.as_deref(), Some("Cranes"));
    assert_eq!(chunks[0].heading_path.as_deref(), Some("The harbour"));
    assert!(chunks.len() > 2, "a long paragraph is cut");
    let text = shown(preview);
    assert!(text.starts_with("# The harbour\nThe harbour is open"), "{text}");
    let end = "# Cranes\nGoliath lifts\n90\u{a0}t — no more.\n- Oil\n- Paint\nName | Load\nGoliath | 90";
    assert!(text.ends_with(end), "{text}");
}

#[tokio::test]
async fn a_notebook_is_read_cell_by_cell_without_its_outputs() {
    let filler = "The harbour is open every day of the year. ".repeat(40);
    let file = serde_json::json!({
        "nbformat": 4,
        "metadata": {"kernelspec": {"language": "python"}},
        "cells": [
            {"cell_type": "markdown", "source": ["# Cranes\n", filler, "\n## Loads"]},
            {"cell_type": "code", "source": ["# the strongest one\n", "best = 'Goliath'"],
             "outputs": [{"output_type": "stream", "text": ["printedword"]}]},
            {"cell_type": "code", "source": [], "outputs": []}
        ]
    });
    let (chunks, preview) = read("cranes.ipynb", file.to_string().as_bytes(), "Goliath").await;
    let last = chunks.last().unwrap();
    assert_eq!(
        last.heading_path.as_deref(),
        Some("Cranes > Loads"),
        "a comment of the code is no heading"
    );
    let text = shown(preview);
    assert!(
        text.ends_with("## Loads\n\n```python\n# the strongest one\nbest = 'Goliath'\n```"),
        "{text}"
    );
}

#[tokio::test]
async fn a_log_is_cut_by_the_hour() {
    let old = "2026-03-13 08:00:00 INFO an old line\n".repeat(60_000);
    let file = format!(
        "{old}2026-03-14T10:12:01.120Z \u{1b}[32mINFO\u{1b}[0m open\n# not a heading\n2026-03-14T10:59:59Z WARN Goliath stopped\n\
         \tat crane.rs:12\n127.0.0.1 - - [14/Mar/2026:11:02:03 +0100] \"GET / HTTP/1.1\" 200\nMar  4 12:00:01 host sshd[7]: bye\n"
    );
    let (chunks, _) = read("server.log", file.as_bytes(), "Goliath").await;
    let stopped = chunks.iter().find(|chunk| chunk.text.contains("Goliath")).unwrap();
    assert_eq!(stopped.heading_path.as_deref(), Some("2026-03-14 10:00"));
    assert!(
        stopped.text.contains("INFO open\n\\# not a heading"),
        "{}",
        stopped.text
    );
    let hours: Vec<_> = chunks
        .iter()
        .rev()
        .take(2)
        .filter_map(|chunk| chunk.heading_path.as_deref())
        .collect();
    assert_eq!(hours, ["Mar 4 12:00", "14/Mar/2026 11:00"]);
    let read: usize = chunks.iter().map(|chunk| chunk.text.len()).sum();
    assert!(read < 3 * 1024 * 1024, "{read}");
}

#[tokio::test]
async fn xml_is_read_as_text_with_its_paths() {
    let file =
        "<?xml version=\"1.0\"?><!-- no --><port xmlns=\"urn:port\"><crane id=\"7\"><name>Goliath &amp; son</name>\
                <load unit=\"t\">90</load></crane><note>Oil <b>every</b> week</note></port>";
    let (_, preview) = read("cranes.xml", file.as_bytes(), "Goliath").await;
    let lines = "# port\ncrane/@id: 7\ncrane/name: Goliath & son\ncrane/load/@unit: t\ncrane/load: 90\nnote: Oil\nnote/b: every\nnote: week";
    assert_eq!(shown(preview), lines);
    // In a repository it is source code.
    let kind = repomemo_ingestion::repo::classify_repo_file("pom.xml", 10, &Default::default()).unwrap();
    assert_eq!(
        (kind.artifact_type, kind.language.as_deref()),
        (ArtifactType::CodeFile, Some("XML"))
    );
}

#[tokio::test]
async fn a_saved_page_is_read_without_its_menus() {
    let filler = "The harbour is open every day of the year. ".repeat(40);
    let page = |body: &str| {
        format!("<!doctype html><html><head><title>Port &amp; sea</title></head><BODY>{body}</BODY></html>")
    };
    let file = page(&format!(
        "<header><h1>Site</h1></header><nav><ul><li>Menu</li></ul></nav><script>let a = '<p>script</p>';</script>\
         <div>Cookies?</div><main><aside>Read also</aside><h1>Cranes</h1><p>{filler}</p><h2>Loads</h2><p>Goliath: 1 &lt; 2</p>\
         <pre>a\n  b</pre></main><footer>Legal</footer>"
    ));
    let (chunks, preview) = read("page.html", file.as_bytes(), "Goliath").await;
    assert_eq!(chunks.last().unwrap().heading_path.as_deref(), Some("Cranes > Loads"));
    let text = shown(preview);
    assert!(text.starts_with("# Cranes\nThe harbour"), "{text}");
    assert!(text.ends_with("## Loads\nGoliath: 1 < 2\na\n  b"), "{text}");
    let plain = page("<header>Top</header><p>Goliath</p><footer>Legal</footer>");
    let (_, preview) = read("plain.htm", plain.as_bytes(), "Goliath").await;
    assert_eq!(shown(preview), "# Port & sea\nGoliath");
}

#[tokio::test]
async fn other_markups_are_read_with_their_headings() {
    let filler = "The harbour is open every day of the year. ".repeat(40);
    let read_text = |name: &'static str, file: String| async move {
        let (chunks, preview) = read(name, file.as_bytes(), "Goliath").await;
        let last = chunks.last().unwrap().heading_path.clone();
        assert_eq!(last.as_deref(), Some("Port > Cranes"), "{name}: {chunks:?}");
        shown(preview)
    };
    let text = read_text("port.rst", format!(
        "====\nPort\n====\n\n{filler}\n\n.. _label:\n\nCranes\n------\n\n.. note:: See :doc:`the guide <guide>`.\n   :class: x\n\nGoliath lifts ``90 t``.\n"
    )).await;
    assert!(
        text.ends_with("## Cranes\n\nSee :doc:`the guide <guide>`.\n\nGoliath lifts `90 t`."),
        "{text}"
    );
    let text = read_text("port.adoc", format!(
        "= Port\n:toc: left\n\n{filler}\n\n// hidden\n[#cranes]\n== Cranes\n.Loads\nGoliath\n[source,sh]\n----\n# run\n----\n"
    )).await;
    assert!(text.ends_with("## Cranes\nLoads\nGoliath\n```\n# run\n```"), "{text}");
    let text = read_text("port.org", format!(
        "#+TITLE: Port\n#+OPTIONS: toc:nil\n{filler}\n** TODO Cranes   :work:\n:PROPERTIES:\n:ID: 7\n:END:\n# hidden\nGoliath\n"
    ).replace("TODO ", "")).await;
    assert!(text.ends_with("## Cranes\nGoliath"), "{text}");
    let text = read_text("port.tex", format!(
        "\\documentclass{{article}}\n\\title{{Port}}\n\\begin{{document}}\n\\maketitle\n{filler}\n\\section{{Cranes}}\\label{{s}} % hidden\n\
         \\textbf{{Goliath}} l\\`eve 90~t \\& co\\^{{u}}te 5\\,\\%~\\cite{{x}}.\n\\begin{{itemize}}\n\\item One\n\\end{{itemize}}\n\\end{{document}}\nAfter"
    )).await;
    assert!(
        text.ends_with("## Cranes\n\nGoliath lève 90 t & coûte 5 % .\n\n- One"),
        "{text}"
    );
}

#[tokio::test]
async fn subtitles_are_read_with_their_times() {
    let file = "1\r\n00:00:01,000 --> 00:00:03,000\r\nWelcome to\r\n<i>the harbour</i>.\r\n\r\n\
                2\r\n00:01:05,500 --> 00:01:08,000\r\nThis is Goliath.\r\n";
    let (chunks, preview) = read("visit.srt", file.as_bytes(), "Goliath").await;
    assert_eq!(chunks.last().unwrap().heading_path.as_deref(), Some("00:01:00"));
    let text = "# 00:00:00\n00:00:01 Welcome to the harbour.\n# 00:01:00\n00:01:05 This is Goliath.";
    assert_eq!(shown(preview), text);
    let file = "WEBVTT\n\nNOTE hidden\n\n01:05.500 --> 01:08.000 align:start\n<v Ada>This is &lt;Goliath&gt;.</v>\n\n\
                01:08.000 --> 01:09.000\n<v Ada>This is &lt;Goliath&gt;.</v>\n";
    let (_, preview) = read("visit.vtt", file.as_bytes(), "Goliath").await;
    assert_eq!(shown(preview), "# 00:01:00\n00:01:05 Ada: This is <Goliath>.");
}

#[tokio::test]
async fn calendars_and_contacts_are_read() {
    let file = "BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Paris\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\n\
                DTSTART;TZID=Europe/Paris:20260314T100000\r\nDTEND;TZID=Europe/Paris:20260314T113000\r\nSUMMARY:Crane \r\n visit\r\n\
                LOCATION:Quay 4\\, north\r\nORGANIZER;CN=\"Ada: L\":mailto:ada@example.com\r\nATTENDEE:mailto:bo@example.com\r\n\
                DESCRIPTION:See Goliath\\nBring boots\r\nBEGIN:VALARM\r\nDESCRIPTION:Reminder\r\nEND:VALARM\r\nEND:VEVENT\r\n\
                BEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20260401\r\nSUMMARY:Closed\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let (chunks, preview) = read("port.ics", file.as_bytes(), "Goliath").await;
    assert_eq!(chunks[0].heading_path.as_deref(), Some("Crane visit"));
    let text = "# Crane visit\nWhen: 2026-03-14 10:00 (Europe/Paris) to 2026-03-14 11:30 (Europe/Paris)\nWhere: Quay 4, north\n\
                Organizer: Ada: L <ada@example.com>\nSee Goliath\nBring boots\nWith: bo@example.com\n\n# Closed\nWhen: 2026-04-01";
    assert_eq!(shown(preview), text);
    let file = "BEGIN:VCARD\nVERSION:2.1\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Gr=C3=\n=BBbe;Ada\nORG:Goliath SA;Cranes\n\
                item1.EMAIL:ada@example.com\nTEL;TYPE=CELL:+33 1\nADR:;;4 quay;Brest;;29200;France\nNOTE:Lifts\nEND:VCARD\n";
    let (_, preview) = read("people.vcf", file.as_bytes(), "Goliath").await;
    let text = "# Ada Grûbe\nOrganization: Goliath SA, Cranes\nEmail: ada@example.com\nPhone: +33 1\n\
                Address: 4 quay, Brest, 29200, France\nLifts";
    assert_eq!(shown(preview), text);
}

#[tokio::test]
async fn json_lines_are_read_one_record_a_line() {
    let file = "{\"name\":\"Titan\",\"load\":40}\n\n{\"name\":\"Goliath\",\"at\":{\"quay\":4},\"tags\":[\"big\",\"old\"],\"log\":[{\"by\":\"Ada\"}],\"x\":null}\nnot json\n";
    let (_, preview) = read("cranes.jsonl", file.as_bytes(), "Goliath").await;
    let text = "load: 40 · name: Titan\n\nat.quay: 4 · log.1.by: Ada · name: Goliath · tags: big, old\nnot json";
    assert_eq!(shown(preview), text);
}

#[tokio::test]
async fn diagrams_are_read_by_their_labels() {
    let model = "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"a\" value=\"&lt;b&gt;Goliath&lt;/b&gt;&lt;br&gt;90 t\" vertex=\"1\"/>\
                 <object id=\"b\" label=\"Quay 4\"><mxCell vertex=\"1\"/></object>\
                 <mxCell id=\"c\" value=\"stands on\" edge=\"1\" source=\"a\" target=\"b\"/></root></mxGraphModel>";
    let text = "# Cranes\nGoliath 90 t\nQuay 4\nGoliath 90 t → Quay 4: stands on";
    let file = format!("<mxfile><diagram name=\"Cranes\">{model}</diagram></mxfile>");
    let (_, preview) = read("cranes.drawio", file.as_bytes(), "Goliath").await;
    assert_eq!(shown(preview), text);
    // The same page, packed as draw.io does.
    let mut packed = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    let encoded: String = model.bytes().map(|byte| format!("%{byte:02X}")).collect();
    std::io::Write::write_all(&mut packed, encoded.as_bytes()).unwrap();
    let packed = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, packed.finish().unwrap());
    let file = format!("<mxfile><diagram name=\"Cranes\">{packed}</diagram></mxfile>");
    let (_, preview) = read("packed.drawio", file.as_bytes(), "Goliath").await;
    assert_eq!(shown(preview), text);
    let (_, preview) = read("flow.mmd", b"graph TD\n  a[Goliath] --> b[Quay 4]\n", "Goliath").await;
    assert_eq!(shown(preview), "```mermaid\ngraph TD\n  a[Goliath] --> b[Quay 4]\n```");
}

#[tokio::test]
async fn photos_of_a_phone_are_pictures() {
    let directory = std::env::temp_dir().join(format!("repomemo-format-photos-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Photos".to_owned()).await.unwrap().id;
    for (name, mime) in [("Goliath.HEIC", "image/heic"), ("Titan.avif", "image/avif")] {
        let upload = core.import_upload(workspace.clone(), name.to_owned(), b"\0\0\0\x18ftyp".to_vec(), None);
        let photo = upload.await.unwrap();
        assert_eq!(
            (&photo.artifact_type, photo.mime_type.as_deref()),
            (&ArtifactType::Image, Some(mime))
        );
        core.index_artifact(photo.id).await.unwrap();
        let request = SearchRequest {
            workspace_id: workspace.clone(),
            query: name.split('.').next().unwrap().to_owned(),
            ..Default::default()
        };
        let found = core.search_workspace(request).await.unwrap();
        assert_eq!(found.first().map(|hit| hit.path.as_str()), Some(name));
    }
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn a_mailbox_gives_its_messages() {
    let file = "From ada@example.com Sat Mar 14 10:00:00 2026\nSubject: Crane: visit\nFrom: Ada <ada@example.com>\n\
                Date: Sat, 14 Mar 2026 10:00:00 +0000\n\nHello,\n\n>From here we see Goliath.\n\n\
                From bo@example.com Sun Mar 15 10:00:00 2026\nSubject: Paint\nFrom: bo@example.com\n\nFrom now on: grey.\n";
    let (_, preview) = read("port.mbox", file.as_bytes(), "Crane").await;
    let lines = "0001 Crane  visit · Ada <ada@example.com> · 2026-03-14";
    assert!(shown(preview).starts_with(lines));
    let messages = repomemo_ingestion::mail_attachments(Path::new("port.mbox"), file.as_bytes()).unwrap();
    let names: Vec<_> = messages.iter().map(|message| message.name.as_str()).collect();
    assert_eq!(names, ["0001 Crane  visit.eml", "0002 Paint.eml"]);
    let (_, _) = read("first.eml", &messages[0].bytes, "Goliath").await;
    let text = String::from_utf8(messages[0].bytes.clone()).unwrap();
    assert!(text.contains("\n\nFrom here we see"), "{text}");
}

#[tokio::test]
async fn an_outlook_mailbox_gives_its_messages() {
    let file = std::fs::read("tests/samples/mailbox.pst").unwrap();
    let messages = repomemo_ingestion::mail_attachments(Path::new("a.pst"), &file).unwrap();
    let names: Vec<_> = messages.iter().map(|message| message.name.as_str()).collect();
    assert_eq!(names, ["0001 Test appointment.eml", "0002 contact name 1.eml"]);
    let text = String::from_utf8(messages[0].bytes.clone()).unwrap();
    assert!(text.contains("\nDate: Tue, 2 Aug 2016 00:27:12 +0000\r\n"), "{text}");
    assert!(text.contains("This is a complete test"), "{text}");
    let lines = shown(document_preview(Path::new("a.pst"), &file));
    assert!(
        lines.starts_with("0001 Test appointment · Unknown · 2016-08-02"),
        "{lines}"
    );
}
