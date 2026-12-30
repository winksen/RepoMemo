//! Files that open only with a password (V0.14.39): their page says so, and indexing them is no failure.

use std::io::{Cursor, Write};

use pdf_extract::{Document, EncryptionState, EncryptionVersion, Object, Permissions, StringFormat};
use repomemo_api::RepoMemoCore;

#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
mod made_files;

fn container(stream: &str, data: &[u8]) -> Vec<u8> {
    let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    file.create_stream(stream).unwrap().write_all(data).unwrap();
    file.flush().unwrap();
    file.into_inner().into_inner()
}

/// A PDF whose text opens with this password; with none, it is only protected against changes.
fn locked_pdf(password: &str) -> Vec<u8> {
    let text = "The crane is inspected every spring, by the harbour office and by nobody else.";
    let mut document = Document::load_mem(&made_files::pdf(&[text])).unwrap();
    let id = Object::String(vec![7; 16], StringFormat::Hexadecimal);
    document.trailer.set("ID", vec![id.clone(), id]);
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &document,
        owner_password: "owner",
        user_password: password,
        key_length: 128,
        permissions: Permissions::all(),
    });
    document.encrypt(&state.unwrap()).unwrap();
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

#[tokio::test]
async fn a_protected_file_says_so_on_its_page() {
    let directory = std::env::temp_dir().join(format!("repomemo-protected-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Locked".to_owned()).await.unwrap().id;
    let mut word = vec![0; 64];
    word[11] = 1;
    let files = [
        ("plan.docx", container("/EncryptedPackage", b"secret"), true),
        ("old.doc", container("/WordDocument", &word), true),
        (
            "old.xls",
            container("/Workbook", &[9, 8, 2, 0, 0, 6, 0x2f, 0, 2, 0, 0, 0]),
            true,
        ),
        ("old.ppt", container("/EncryptedSummary", b"secret"), true),
        ("locked.pdf", locked_pdf("1234"), true),
        ("read-only.pdf", locked_pdf(""), false),
    ];
    for (name, bytes, protected) in files {
        let file = core
            .import_upload(workspace.clone(), name.to_owned(), bytes, None)
            .await
            .unwrap();
        core.index_artifact(file.id.clone()).await.unwrap();
        let detail = core.get_artifact(file.id).await.unwrap();
        let left_out = detail.metadata["document"]["reading"]["left_out"].to_string();
        assert_eq!(
            left_out.contains("protected by a password"),
            protected,
            "{name}: {left_out}"
        );
        assert_eq!(detail.chunks.is_empty(), protected, "{name}");
    }
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
