//! Office archives and PDFs made by the tests, so that none is kept as bytes.

/// The CRC-32 of a ZIP entry.
fn checksum(data: &[u8]) -> u32 {
    !data.iter().fold(!0_u32, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| (sum >> 1) ^ (0xedb8_8320 * (sum & 1)))
    })
}

/// A ZIP archive of uncompressed entries.
pub fn stored_zip(entries: &[(String, String)]) -> Vec<u8> {
    let (mut bytes, mut central) = (Vec::new(), Vec::new());
    for (name, data) in entries {
        let mut facts = 20_u16.to_le_bytes().to_vec();
        facts.extend([0; 8]);
        facts.extend(checksum(data.as_bytes()).to_le_bytes());
        facts.extend((data.len() as u32).to_le_bytes());
        facts.extend((data.len() as u32).to_le_bytes());
        facts.extend((name.len() as u16).to_le_bytes());
        facts.extend([0; 2]);
        central.extend(b"PK\x01\x02\x14\x00");
        central.extend(&facts);
        central.extend([0; 10]);
        central.extend((bytes.len() as u32).to_le_bytes());
        central.extend(name.as_bytes());
        bytes.extend(b"PK\x03\x04");
        bytes.extend(&facts);
        bytes.extend(name.as_bytes());
        bytes.extend(data.as_bytes());
    }
    let start = bytes.len() as u32;
    bytes.extend(&central);
    bytes.extend(b"PK\x05\x06\0\0\0\0");
    bytes.extend([(entries.len() as u16).to_le_bytes(); 2].concat());
    bytes.extend((central.len() as u32).to_le_bytes());
    bytes.extend(start.to_le_bytes());
    bytes.extend([0; 2]);
    bytes
}

/// A PDF with one page for each part, its lines broken at about 90 characters.
pub fn pdf(pages: &[&str]) -> Vec<u8> {
    let content = |page: &&str| {
        let mut lines = vec![String::new()];
        for word in page.split_whitespace() {
            if lines.last().unwrap().len() + word.len() > 90 {
                lines.push(String::new());
            }
            let line = lines.last_mut().unwrap();
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        let shown: String = lines
            .iter()
            .map(|line| {
                let hex: String = line.chars().map(|letter| format!("{:02X}", letter as u32)).collect();
                format!("<{hex}> Tj 0 -16 Td ")
            })
            .collect();
        format!("BT /F1 11 Tf 50 790 Td {shown}ET")
    };
    pdf_drawn(&pages.iter().map(content).collect::<Vec<_>>(), &[])
}

/// A PDF whose pages hold these texts, each at its place from the bottom left, in its size: `(50.0, 700.0, 11.0, "Text")`.
pub fn pdf_placed(pages: &[Vec<(f64, f64, f64, &str)>]) -> Vec<u8> {
    pdf_outlined(pages, &[])
}

/// The same with an outline: titles, each with its page from 0.
pub fn pdf_outlined(pages: &[Vec<(f64, f64, f64, &str)>], outline: &[(&str, usize)]) -> Vec<u8> {
    let text = |(x, y, size, text): &(f64, f64, f64, &str)| {
        let hex: String = text.chars().map(|letter| format!("{:02X}", letter as u32)).collect();
        format!("BT /F1 {size} Tf {x} {y} Td <{hex}> Tj ET\n")
    };
    pdf_drawn(
        &pages
            .iter()
            .map(|page| page.iter().map(text).collect())
            .collect::<Vec<String>>(),
        outline,
    )
}

fn pdf_drawn(pages: &[String], outline: &[(&str, usize)]) -> Vec<u8> {
    let kids: String = (0..pages.len()).map(|at| format!("{} 0 R ", 4 + at * 2)).collect();
    let mut objects = vec![
        if outline.is_empty() {
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned()
        } else {
            format!(
                "<< /Type /Catalog /Pages 2 0 R /Outlines {} 0 R >>",
                4 + pages.len() * 2
            )
        },
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_owned(),
    ];
    for (at, content) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + at * 2
        ));
        objects.push(format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()));
    }
    if !outline.is_empty() {
        let root = objects.len() + 1;
        let last = root + outline.len();
        objects.push(format!(
            "<< /Type /Outlines /First {} 0 R /Last {last} 0 R /Count {} >>",
            root + 1,
            outline.len()
        ));
        for (at, (title, page)) in outline.iter().enumerate() {
            let this = root + 1 + at;
            let next = if this < last {
                format!("/Next {} 0 R", this + 1)
            } else {
                String::new()
            };
            objects.push(format!(
                "<< /Title ({title}) /Parent {root} 0 R /Dest [{} 0 R /Fit] {next} >>",
                4 + page * 2
            ));
        }
    }
    let mut file = "%PDF-1.4\n".to_owned();
    let mut places = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        places.push(file.len());
        file.push_str(&format!("{} 0 obj\n{object}\nendobj\n", at + 1));
    }
    let start = file.len();
    file.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for place in places {
        file.push_str(&format!("{place:010} 00000 n \n"));
    }
    file.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n",
        objects.len() + 1
    ));
    file.into_bytes()
}
