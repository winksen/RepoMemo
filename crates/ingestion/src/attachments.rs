//! The files that came with a mail (V0.14.36), taken out by the document reader in its own process.

use std::io::Cursor;
use std::path::Path;

use anyhow::{Context, Result};
use mail_parser::{MessageParser, MimeHeaders};

use crate::budget::within_budget;
use crate::documents::{msg_attachments, Msg};
use crate::extension;
use crate::mailbox;
use crate::reader::{read_in_process, RequestKind};

const MOST_FILES: usize = 50;
/// What one mail gives in all; an answer of the reader holds 64 MiB.
const MOST_BYTES: usize = 60 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailAttachment {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The messages of a mailbox, or the attachments of a mail, without the pictures that are part of its text, such as the logo of a signature.
pub fn mail_attachments(path: &Path, bytes: &[u8]) -> Result<Vec<MailAttachment>> {
    let name = format!("mail.{}", extension(path).unwrap_or_default());
    let answer = match read_in_process(RequestKind::Attachments, "document reader", &name, bytes) {
        Some(answer) => answer?,
        None => {
            let bytes = bytes.to_vec();
            within_budget("document reader", move || serve_attachments(&name, &bytes))?
        }
    };
    unpack(&answer).context("The document reader gave attachments that could not be read.")
}

/// The reader's side: each file as the length of its name, its name, its length and its bytes.
pub(crate) fn serve_attachments(name: &str, bytes: &[u8]) -> Result<Vec<u8>> {
    let is_mailbox = mailbox::is_mailbox(Path::new(name));
    let files = if is_mailbox {
        mailbox::messages(Path::new(name), bytes)?
    } else if name.ends_with(".msg") {
        let mut compound: Msg = cfb::CompoundFile::open(Cursor::new(bytes))?;
        msg_attachments(&mut compound)
    } else {
        let message = MessageParser::default()
            .parse(bytes)
            .context("could not parse this e-mail message")?;
        let of_text = |part: &mail_parser::MessagePart| {
            part.content_id().is_some() && !part.content_disposition().is_some_and(|kind| kind.is_attachment())
        };
        let files = message.attachments().filter(|part| !of_text(part));
        files
            .map(|part| MailAttachment {
                name: part.attachment_name().unwrap_or_default().to_owned(),
                bytes: part.contents().to_vec(),
            })
            .collect()
    };
    let mut answer = Vec::new();
    for file in files
        .into_iter()
        .take(if is_mailbox { mailbox::MOST_MESSAGES } else { MOST_FILES })
    {
        let name = file_name(&file.name);
        if name.is_empty() || file.bytes.is_empty() || answer.len() + file.bytes.len() > MOST_BYTES {
            continue;
        }
        for part in [name.as_bytes(), &file.bytes] {
            answer.extend((part.len() as u32).to_be_bytes());
            answer.extend(part);
        }
    }
    Ok(answer)
}

/// The sender chose the name: no folder, no control character, and no longer than a file name is.
fn file_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let name: String = name.chars().filter(|letter| !letter.is_control()).collect();
    let (stem, end) = name.rsplit_once('.').unwrap_or((&name, ""));
    let stem: String = stem.trim().chars().take(150).collect();
    // Without an ending nothing says what the file is.
    if stem.is_empty() || end.is_empty() || end.len() > 10 {
        return String::new();
    }
    format!("{stem}.{end}")
}

fn unpack(mut answer: &[u8]) -> Option<Vec<MailAttachment>> {
    let mut part = || {
        let (length, rest) = answer.split_first_chunk::<4>()?;
        let (bytes, rest) = rest.split_at_checked(u32::from_be_bytes(*length) as usize)?;
        answer = rest;
        Some(bytes)
    };
    let mut files = Vec::new();
    while let Some(name) = part() {
        files.push(MailAttachment {
            name: String::from_utf8(name.to_vec()).ok()?,
            bytes: part()?.to_vec(),
        });
    }
    answer.is_empty().then_some(files)
}
