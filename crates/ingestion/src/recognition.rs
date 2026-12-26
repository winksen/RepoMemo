//! Text recognition of pictures with Tesseract, when it is installed (V0.14.22).
//!
//! The pictures of a scanned PDF are taken out by the document reader, in its own process and within its limits. Tesseract then gets
//! one picture on its standard input and nothing else: no file of this server, no key, and an end when it takes too long.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use pdf_extract::{Dictionary, Document, Object, Stream};

use crate::budget::within_budget;
use crate::reader::{read_in_process, RequestKind};

/// What one page gives at most: a page made of more pieces is not a scan.
const PICTURES_A_PAGE: usize = 20;
/// A side shorter than this holds no line of text worth reading (a logo, a rule).
const SMALLEST_SIDE: i64 = 60;
/// An A4 page scanned at 600 dots an inch has 35 million. What a page gives in all stays under this too.
const LARGEST_PIXELS: usize = 40_000_000;
/// The pictures of one answer, so that a long scan is taken out in several.
const PICTURE_BYTES: usize = 24 * 1024 * 1024;
const PICTURE_TIME: Duration = Duration::from_secs(120);
const LARGEST_ANSWER: u64 = 16 * 1024 * 1024;

/// A picture of a PDF's page, in a format Tesseract opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagePicture {
    pub page: u32,
    pub bytes: Vec<u8>,
}

/// What was read in a picture.
#[derive(Debug, Clone, PartialEq)]
pub struct RecognizedText {
    pub text: String,
    /// How sure the program is of the words, 0 to 100 on average.
    pub confidence: u8,
}

/// The pictures on these pages of a PDF, and the pages left for the next call. A page whose pictures cannot be used gives none.
pub fn page_pictures(bytes: &[u8], pages: &[u32]) -> Result<(Vec<PagePicture>, Vec<u32>)> {
    // They travel as the name of the request, which is short, so a long list goes in several calls.
    let (now, later) = pages.split_at(pages.len().min(5_000));
    let name = serde_json::to_string(now)?;
    let answer = match read_in_process(RequestKind::Pictures, "document reader", &name, bytes) {
        Some(answer) => answer?,
        None => {
            let bytes = bytes.to_vec();
            within_budget("document reader", move || serve_pictures(&name, &bytes))?
        }
    };
    let (pictures, done) = unpack(&answer).context("The document reader gave pictures that could not be read.")?;
    let left = now
        .iter()
        .copied()
        .filter(|page| *page > done)
        .chain(later.iter().copied())
        .collect();
    Ok((pictures, left))
}

/// The reader's side: the last page looked at, then each picture as its page, its length and its bytes.
pub(crate) fn serve_pictures(name: &str, bytes: &[u8]) -> Result<Vec<u8>> {
    let wanted: Vec<u32> = serde_json::from_str(name)?;
    let read = std::panic::catch_unwind(|| -> Result<Vec<u8>> {
        let document = Document::load_mem(bytes)?;
        let pages = document.get_pages();
        let mut answer = vec![0; 4];
        for page in wanted {
            if let Some(id) = pages.get(&page) {
                for picture in pictures_of(&document, *id) {
                    answer.extend(page.to_be_bytes());
                    answer.extend((picture.len() as u32).to_be_bytes());
                    answer.extend(picture);
                }
            }
            answer[..4].copy_from_slice(&page.to_be_bytes());
            if answer.len() > PICTURE_BYTES {
                break;
            }
        }
        Ok(answer)
    });
    read.unwrap_or_else(|_| bail!("The PDF's pictures could not be read."))
}

fn unpack(mut answer: &[u8]) -> Option<(Vec<PagePicture>, u32)> {
    let number = |answer: &mut &[u8]| {
        let (first, rest) = answer.split_first_chunk::<4>()?;
        *answer = rest;
        Some(u32::from_be_bytes(*first))
    };
    let done = number(&mut answer)?;
    let mut pictures = Vec::new();
    while !answer.is_empty() {
        let (page, length) = (number(&mut answer)?, number(&mut answer)? as usize);
        let (bytes, rest) = answer.split_at_checked(length)?;
        answer = rest;
        pictures.push(PagePicture {
            page,
            bytes: bytes.to_vec(),
        });
    }
    Some((pictures, done))
}

fn pictures_of(document: &Document, page: pdf_extract::ObjectId) -> Vec<Vec<u8>> {
    let Ok((own, others)) = document.get_page_resources(page) else {
        return Vec::new();
    };
    let others = others.into_iter().filter_map(|id| document.get_dictionary(id).ok());
    let mut open: Vec<(&Dictionary, u8)> = own.into_iter().chain(others).map(|resources| (resources, 0)).collect();
    let mut pictures: Vec<Vec<u8>> = Vec::new();
    while let Some((resources, depth)) = open.pop() {
        let objects = resources
            .get(b"XObject")
            .ok()
            .and_then(|value| resolved(document, value));
        for (_, object) in objects
            .and_then(|value| value.as_dict().ok())
            .into_iter()
            .flat_map(Dictionary::iter)
        {
            let Some(stream) = resolved(document, object).and_then(|value| value.as_stream().ok()) else {
                continue;
            };
            match stream.dict.get(b"Subtype").and_then(Object::as_name) {
                Ok(b"Image") if pictures.len() < PICTURES_A_PAGE => {
                    let held: usize = pictures.iter().map(Vec::len).sum();
                    pictures.extend(picture(document, stream).filter(|one| held + one.len() <= LARGEST_PIXELS + 100));
                }
                // Some scanners put the picture in a form.
                Ok(b"Form") if depth < 2 => {
                    let inner = stream
                        .dict
                        .get(b"Resources")
                        .ok()
                        .and_then(|value| resolved(document, value));
                    open.extend(
                        inner
                            .and_then(|value| value.as_dict().ok())
                            .map(|inner| (inner, depth + 1)),
                    );
                }
                _ => {}
            }
        }
    }
    pictures
}

fn resolved<'a>(document: &'a Document, value: &'a Object) -> Option<&'a Object> {
    document.dereference(value).ok().map(|(_, value)| value)
}

/// One picture as a file of its own: a JPEG as it is, a fax page inside a TIFF, plain dots as a PNM.
/// shortcut: JBIG2 pictures are left out, since Tesseract cannot open them; draw the page when scans of that kind matter.
fn picture(document: &Document, stream: &Stream) -> Option<Vec<u8>> {
    let number = |key: &[u8]| {
        let value = stream.dict.get(key).ok().and_then(|value| resolved(document, value))?;
        value.as_i64().ok()
    };
    let (width, height) = (number(b"Width")?, number(b"Height")?);
    if width < SMALLEST_SIDE || height < SMALLEST_SIDE || width.checked_mul(height)? > LARGEST_PIXELS as i64 {
        return None;
    }
    let mask = stream.dict.get(b"ImageMask").and_then(Object::as_bool).unwrap_or(false);
    let filters = stream.filters().unwrap_or_default();
    match filters.as_slice() {
        [b"DCTDecode" | b"JPXDecode"] => Some(stream.content.clone()),
        [b"CCITTFaxDecode"] => fax_page(document, stream, width, height),
        _ => {
            let dots = stream.decompressed_content().ok()?;
            let (width, height) = (width as usize, height as usize);
            if mask || number(b"BitsPerComponent") == Some(1) {
                let length = width.div_ceil(8) * height;
                // A dot that is 1 is white in a PDF and black in a PBM. In a mask, 0 is what gets painted.
                let dots = dots.get(..length)?.iter().map(|byte| !byte);
                return Some(
                    format!("P4\n{width} {height}\n")
                        .into_bytes()
                        .into_iter()
                        .chain(dots)
                        .collect(),
                );
            }
            if number(b"BitsPerComponent") != Some(8) {
                return None;
            }
            // The number of colours is known by the length, whatever the colour space is called.
            let sum = |dot: &[u8]| dot.iter().map(|value| u16::from(*value)).sum::<u16>();
            let grey: Vec<u8> = match dots.len() / (width * height) {
                1 | 2 => dots,
                3 => dots
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|light| (sum(light) / 3) as u8)
                    .collect(),
                4 => dots
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|ink| 255 - sum(ink).min(255) as u8)
                    .collect(),
                _ => return None,
            };
            let grey = grey.into_iter().take(width * height);
            Some(
                format!("P5\n{width} {height}\n255\n")
                    .into_bytes()
                    .into_iter()
                    .chain(grey)
                    .collect(),
            )
        }
    }
}

/// A page kept as a fax, which is how scanners keep black and white, with the header of a TIFF before it.
fn fax_page(document: &Document, stream: &Stream, width: i64, height: i64) -> Option<Vec<u8>> {
    let given = stream
        .dict
        .get(b"DecodeParms")
        .ok()
        .and_then(|value| resolved(document, value));
    let given = match given {
        Some(Object::Array(all)) => all.first().and_then(|value| resolved(document, value)),
        given => given,
    };
    let given = given.and_then(|value| value.as_dict().ok());
    let number = |key: &[u8], usual: i64| given.and_then(|all| all.get(key).ok()?.as_i64().ok()).unwrap_or(usual);
    let kind = number(b"K", 0);
    let width = u32::try_from(number(b"Columns", 1728))
        .ok()
        .filter(|columns| *columns > 0)
        .unwrap_or(width as u32);
    let length = u32::try_from(stream.content.len()).ok()?;
    let entries: [(u16, u32); 9] = [
        (256, width),
        (257, height as u32),
        (258, 1),
        (259, if kind < 0 { 4 } else { 3 }),
        // White is 0 inside a fax, whatever the PDF makes of it afterwards.
        (262, 0),
        (273, 8 + 2 + 9 * 12 + 4),
        (278, height as u32),
        (279, length),
        (292, u32::from(kind > 0)),
    ];
    let mut tiff = b"II*\0\x08\0\0\0".to_vec();
    tiff.extend((entries.len() as u16).to_le_bytes());
    for (tag, value) in entries {
        tiff.extend(tag.to_le_bytes());
        tiff.extend(4u16.to_le_bytes());
        tiff.extend(1u32.to_le_bytes());
        tiff.extend(value.to_le_bytes());
    }
    tiff.extend([0; 4]);
    tiff.extend(&stream.content);
    Some(tiff)
}

/// Tesseract, as it was found on this machine.
#[derive(Debug, Clone)]
pub struct TextRecognizer {
    program: PathBuf,
    languages: Vec<String>,
    turns_pages: bool,
}

impl TextRecognizer {
    /// Asks the program which languages it has; `None` when it does not answer as Tesseract does.
    pub fn at(program: &Path) -> Option<Self> {
        let answer = run(program, &["--list-langs"], &[], Duration::from_secs(20)).ok()?;
        let answer = String::from_utf8_lossy(&answer).into_owned();
        // The first line says how many there are and where.
        let all: Vec<String> = answer
            .lines()
            .skip(1)
            .map(str::trim)
            .filter(|line| is_language(line))
            .map(str::to_owned)
            .collect();
        let turns_pages = all.iter().any(|language| language == "osd");
        let languages: Vec<String> = all
            .into_iter()
            .filter(|language| language != "osd" && language != "equ")
            .collect();
        (!languages.is_empty()).then_some(Self {
            program: program.to_owned(),
            languages,
            turns_pages,
        })
    }

    /// Looks for the program where it is usually installed.
    pub fn find() -> Option<Self> {
        let name = if cfg!(windows) { "tesseract.exe" } else { "tesseract" };
        let known: &[&str] = if cfg!(windows) {
            &["C:\\Program Files\\Tesseract-OCR\\tesseract.exe"]
        } else {
            &[
                "/usr/bin/tesseract",
                "/usr/local/bin/tesseract",
                "/opt/homebrew/bin/tesseract",
            ]
        };
        let on_path = std::env::var_os("PATH")?;
        std::env::split_paths(&on_path)
            .map(|folder| folder.join(name))
            .chain(known.iter().map(PathBuf::from))
            .find(|program| program.is_file())
            .and_then(|program| Self::at(&program))
    }

    pub fn languages(&self) -> &[String] {
        &self.languages
    }

    /// Those of the chosen languages that are installed, or else three of the installed ones, English first: each one more makes
    /// reading slower.
    fn reads_with(&self, chosen: &[String]) -> String {
        let mut with: Vec<&str> = chosen
            .iter()
            .map(String::as_str)
            .filter(|one| self.languages.iter().any(|has| has == one))
            .collect();
        if with.is_empty() {
            with = self.languages.iter().map(String::as_str).collect();
            with.sort_by_key(|language| *language != "eng");
            with.truncate(3);
        }
        with.join("+")
    }

    /// The text of a picture, or nothing when it holds none.
    pub fn read(&self, picture: &[u8], chosen: &[String]) -> Result<Option<RecognizedText>> {
        let languages = self.reads_with(chosen);
        // 1 finds the columns and turns a page that lies on its side; 3 finds the columns only.
        let layout = if self.turns_pages { "1" } else { "3" };
        let answer = run(
            &self.program,
            &["stdin", "stdout", "-l", &languages, "--psm", layout, "tsv"],
            picture,
            PICTURE_TIME,
        )?;
        Ok(text_of_table(&String::from_utf8_lossy(&answer)))
    }
}

fn is_language(name: &str) -> bool {
    !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Runs the program with nothing of this server's environment but what it needs to start.
fn run(program: &Path, arguments: &[&str], input: &[u8], limit: Duration) -> Result<Vec<u8>> {
    let mut command = Command::new(program);
    command.args(arguments).env_clear().env("OMP_THREAD_LIMIT", "1");
    for name in ["PATH", "SystemRoot", "TESSDATA_PREFIX", "LD_LIBRARY_PATH"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().context("Tesseract could not be started")?;
    let mut stdin = child.stdin.take().context("Tesseract has no input")?;
    let stdout = child.stdout.take().context("Tesseract has no output")?;
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let _ = stdin.write_all(input);
        });
        let answer = scope.spawn(move || {
            let mut answer = Vec::new();
            let _ = stdout.take(LARGEST_ANSWER).read_to_end(&mut answer);
            answer
        });
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if started.elapsed() > limit {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Tesseract took longer than {} seconds", limit.as_secs());
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        if !status.success() {
            bail!("Tesseract could not read the picture");
        }
        Ok(answer.join().unwrap_or_default())
    })
}

/// The lines of Tesseract's table of words, with a blank line between paragraphs.
fn text_of_table(table: &str) -> Option<RecognizedText> {
    let (mut text, mut place, mut sure, mut words) = (String::new(), None, 0.0, 0u32);
    for row in table.lines() {
        // level, page, block, paragraph, line, word, left, top, width, height, confidence, text
        let cells: Vec<&str> = row.splitn(12, '\t').collect();
        let [level, _, block, paragraph, line, .., confidence, word] = cells.as_slice() else {
            continue;
        };
        let (Ok(confidence), word) = (confidence.parse::<f64>(), word.trim()) else {
            continue;
        };
        if *level != "5" || word.is_empty() || confidence < 0.0 {
            continue;
        }
        let here = (*block, *paragraph, *line);
        match place {
            None => {}
            Some(before) if before == here => text.push(' '),
            Some((block, paragraph, _)) if (block, paragraph) == (here.0, here.1) => text.push('\n'),
            Some(_) => text.push_str("\n\n"),
        }
        place = Some(here);
        text.push_str(word);
        sure += confidence.min(100.0);
        words += 1;
    }
    (words > 0).then(|| RecognizedText {
        text,
        confidence: (sure / f64::from(words)).round() as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf_extract::dictionary;

    /// A PDF whose pages each show one picture.
    fn scan(pictures: Vec<Stream>) -> Vec<u8> {
        let mut document = Document::with_version("1.5");
        let parent = document.new_object_id();
        let pages: Vec<Object> = pictures
            .into_iter()
            .map(|picture| {
                let picture = document.add_object(picture);
                let page = dictionary! {
                    "Type" => "Page", "Parent" => parent, "Resources" => dictionary! { "XObject" => dictionary! { "Im0" => picture } },
                };
                document.add_object(page).into()
            })
            .collect();
        let count = pages.len() as i64;
        document.objects.insert(
            parent,
            dictionary! { "Type" => "Pages", "Kids" => pages, "Count" => count }.into(),
        );
        let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => parent });
        document.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        document.save_to(&mut bytes).unwrap();
        bytes
    }

    fn image(filter: Option<&str>, bits: i64, content: Vec<u8>) -> Stream {
        let mut dict = dictionary! { "Subtype" => "Image", "Width" => 80, "Height" => 60, "BitsPerComponent" => bits };
        if let Some(filter) = filter {
            dict.set("Filter", Object::Name(filter.as_bytes().to_vec()));
        }
        Stream::new(dict, content)
    }

    #[test]
    fn each_kind_of_scanned_page_gives_a_picture_tesseract_opens() {
        let mut fax = image(Some("CCITTFaxDecode"), 1, vec![1, 2, 3]);
        fax.dict.set("DecodeParms", dictionary! { "K" => -1, "Columns" => 80 });
        let pdf = scan(vec![
            image(Some("DCTDecode"), 8, vec![0xFF, 0xD8, 0xFF]),
            image(None, 1, vec![0xFF; 600]),
            image(None, 8, vec![7; 80 * 60 * 3]),
            fax,
            image(Some("JBIG2Decode"), 1, vec![1]),
        ]);
        let (pictures, left) = page_pictures(&pdf, &[1, 2, 3, 4, 5]).unwrap();
        assert!(left.is_empty());
        let starts: Vec<(u32, &[u8])> = pictures.iter().map(|one| (one.page, &one.bytes[..3])).collect();
        assert_eq!(
            starts,
            [(1, &[0xFF, 0xD8, 0xFF][..]), (2, b"P4\n"), (3, b"P5\n"), (4, b"II*")]
        );
        assert_eq!(pictures[1].bytes.last(), Some(&0), "white stays white");
        assert_eq!(pictures[3].bytes[122..], [1, 2, 3], "the fax follows its header");
        assert_eq!(
            page_pictures(&pdf, &[2]).unwrap().0.len(),
            1,
            "only the pages asked for"
        );
    }

    #[test]
    fn words_become_lines_and_paragraphs_with_their_confidence() {
        let table = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
            1\t1\t0\t0\t0\t0\t0\t0\t9\t9\t-1\t\n\
            5\t1\t1\t1\t1\t1\t0\t0\t9\t9\t96.5\tContrat\n5\t1\t1\t1\t1\t2\t0\t0\t9\t9\t91.5\tsigné\n\
            5\t1\t1\t1\t2\t1\t0\t0\t9\t9\t90\tà\n5\t1\t2\t1\t1\t1\t0\t0\t9\t9\t82\tMetz\n5\t1\t2\t1\t1\t2\t0\t0\t9\t9\t95\t \n";
        let read = text_of_table(table).unwrap();
        assert_eq!(read.text, "Contrat signé\nà\n\nMetz");
        assert_eq!(read.confidence, 90);
        assert_eq!(text_of_table("level\n"), None);
    }

    #[test]
    fn a_language_that_is_not_installed_is_left_out() {
        let has = |languages: &[&str]| TextRecognizer {
            program: PathBuf::new(),
            languages: languages.iter().map(|&one| one.to_owned()).collect(),
            turns_pages: true,
        };
        assert_eq!(
            has(&["deu", "eng", "fra"]).reads_with(&["fra".to_owned(), "ara".to_owned()]),
            "fra"
        );
        assert_eq!(has(&["ara", "deu", "eng", "fra"]).reads_with(&[]), "eng+ara+deu");
    }
}
