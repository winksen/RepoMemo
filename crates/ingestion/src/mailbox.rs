//! Mailboxes kept in one file: `.mbox` and Outlook's `.pst` (V0.14.58). Each message becomes a mail of its own.

use std::io::Cursor;
use std::path::Path;
use std::rc::Rc;

use anyhow::{Context, Result};
use mail_parser::DateTime;
use outlook_pst::ltp::prop_context::PropertyValue;
use outlook_pst::messaging::folder::Folder;
use outlook_pst::messaging::store::{AnsiStore, Store, UnicodeStore};
use outlook_pst::ndb::node_id::NodeId;
use outlook_pst::{AnsiPstFile, UnicodePstFile};

use crate::attachments::MailAttachment;
use crate::documents::read_email;
use crate::extension;

/// The most messages of one mailbox that are read.
pub(crate) const MOST_MESSAGES: usize = 5_000;
/// Folders inside folders; a damaged file can name one inside itself.
const DEEPEST_FOLDER: usize = 20;

pub(crate) fn is_mailbox(path: &Path) -> bool {
    matches!(extension(path).as_deref(), Some("mbox" | "pst"))
}

/// The messages of a mailbox, each as an `.eml` file named by its number and its subject.
pub(crate) fn messages(path: &Path, bytes: &[u8]) -> Result<Vec<MailAttachment>> {
    let messages = if extension(path).as_deref() == Some("pst") {
        outlook(bytes)?
    } else {
        mbox(bytes)
    };
    let named = messages.into_iter().take(MOST_MESSAGES).enumerate().map(|(at, bytes)| {
        let subject = read_email(Path::new("message.eml"), &bytes)
            .ok()
            .and_then(|mail| mail.subject);
        let subject = subject.unwrap_or_else(|| "Without a subject".to_owned());
        let subject = subject.replace(['/', '\\', ':', '.'], " ");
        MailAttachment {
            name: format!("{:04} {}.eml", at + 1, subject.trim()),
            bytes,
        }
    });
    Ok(named.collect())
}

/// What a mailbox holds, one line a message. Their words are read in the messages themselves.
pub(crate) fn listing(path: &Path, bytes: &[u8], left_out: &mut Vec<String>) -> Result<String> {
    let messages = messages(path, bytes)?;
    if messages.len() == MOST_MESSAGES {
        left_out.push(format!("Only the first {MOST_MESSAGES} messages were read."));
    }
    if extension(path).as_deref() == Some("pst") {
        left_out.push("The attachments of its messages were not read.".to_owned());
    }
    let lines = messages.iter().map(|message| {
        let mail = read_email(Path::new("message.eml"), &message.bytes).ok();
        let (from, date) = mail.map(|mail| (mail.from, mail.date)).unwrap_or_default();
        let name = message.name.trim_end_matches(".eml");
        let parts = [Some(name.to_owned()), from, date];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    });
    Ok(lines.collect::<Vec<_>>().join("\n"))
}

/// A message starts at a line `From …` that follows an empty one; such a line inside a message has a `>` before it.
fn mbox(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut messages: Vec<Vec<u8>> = Vec::new();
    let mut after_empty = true;
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        if after_empty && line.starts_with(b"From ") {
            if messages.len() == MOST_MESSAGES {
                break;
            }
            messages.push(Vec::new());
        } else if let Some(message) = messages.last_mut() {
            let quoted = line.iter().take_while(|byte| **byte == b'>').count();
            let unquoted = quoted > 0 && line[quoted..].starts_with(b"From ");
            message.extend(&line[usize::from(unquoted)..]);
        }
        after_empty = line.trim_ascii().is_empty();
    }
    messages
}

fn outlook(bytes: &[u8]) -> Result<Vec<Vec<u8>>> {
    let file = || Box::new(Cursor::new(bytes.to_vec()));
    // Two layouts: the one since Outlook 2003, and the one before.
    let store: Rc<dyn Store> = match UnicodePstFile::read_from(file()) {
        Ok(file) => UnicodeStore::read(Rc::new(file)).context("the mailbox could not be read")?,
        Err(_) => {
            let file = AnsiPstFile::read_from(file()).context("this does not look like an Outlook mailbox")?;
            AnsiStore::read(Rc::new(file)).context("the mailbox could not be read")?
        }
    };
    let top = store.properties().ipm_sub_tree_entry_id()?;
    let mut messages = Vec::new();
    read_folder(&store, &store.open_folder(&top)?, 0, &mut messages);
    Ok(messages)
}

/// A folder or a message that cannot be read does not stop the others.
fn read_folder(store: &Rc<dyn Store>, folder: &Rc<dyn Folder>, depth: usize, messages: &mut Vec<Vec<u8>>) {
    for row in folder
        .contents_table()
        .into_iter()
        .flat_map(|table| table.rows_matrix())
    {
        if messages.len() == MOST_MESSAGES {
            return;
        }
        messages.extend(read_message(store, u32::from(row.id())));
    }
    if depth == DEEPEST_FOLDER {
        return;
    }
    for row in folder
        .hierarchy_table()
        .into_iter()
        .flat_map(|table| table.rows_matrix())
    {
        let id = store.properties().make_entry_id(NodeId::from(u32::from(row.id())));
        if let Ok(folder) = id.and_then(|id| store.open_folder(&id)) {
            read_folder(store, &folder, depth + 1, messages);
        }
    }
}

/// A message of Outlook as a mail.
fn read_message(store: &Rc<dyn Store>, row: u32) -> Option<Vec<u8>> {
    let id = store.properties().make_entry_id(NodeId::from(row)).ok()?;
    let message = store.open_message(&id, None).ok()?;
    let properties = message.properties();
    let text = |id: u16| match properties.get(id)? {
        PropertyValue::Unicode(value) => Some(String::from_utf16_lossy(value.buffer())),
        PropertyValue::String8(value) => Some(repomemo_domain::decode_text_lossy(value.buffer()).into_owned()),
        PropertyValue::Binary(value) => Some(repomemo_domain::decode_text_lossy(value.buffer()).into_owned()),
        _ => None,
    };
    let text = |id: u16| {
        text(id)
            .map(|text| text.trim_end_matches('\0').to_owned())
            .filter(|text| !text.trim().is_empty())
    };
    let mut mail = String::new();
    let mut header = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            let value = value.split(['\r', '\n']).map(str::trim).collect::<Vec<_>>().join(" ");
            mail.push_str(&format!("{name}: {value}\r\n"));
        }
    };
    // A subject can start with two signs that say how long its `RE: ` is.
    let subject = text(0x0037).map(|subject| match subject.strip_prefix('\u{1}') {
        Some(rest) => rest.chars().skip(1).collect(),
        None => subject,
    });
    header("Subject", subject);
    let address = text(0x5D01).or_else(|| text(0x0C1F));
    header(
        "From",
        match (text(0x0C1A), address) {
            (Some(name), Some(address)) if name != address => {
                Some(format!("\"{}\" <{address}>", name.replace('"', "")))
            }
            (name, address) => address.or(name),
        },
    );
    let people = |id: u16| text(id).map(|people| people.replace(';', ","));
    header("To", people(0x0E04));
    header("Cc", people(0x0E03));
    let sent = [0x0039, 0x0E06].into_iter().find_map(|id| match properties.get(id) {
        // Tenths of a microsecond since 1601.
        Some(PropertyValue::Time(time)) => Some(time / 10_000_000 - 11_644_473_600),
        _ => None,
    });
    header("Date", sent.map(|sent| DateTime::from_timestamp(sent).to_rfc822()));
    for (name, id) in [("Message-ID", 0x1035), ("In-Reply-To", 0x1042), ("References", 0x1039)] {
        header(name, text(id));
    }
    let (kind, body) = match text(0x1000) {
        Some(body) => ("plain", body),
        None => ("html", text(0x1013).unwrap_or_default()),
    };
    mail.push_str(&format!(
        "MIME-Version: 1.0\r\nContent-Type: text/{kind}; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n{body}\r\n"
    ));
    Some(mail.into_bytes())
}
