//! The declarations that are read in each language (V0.14.59 and after), and the passages cut at them.

use repomemo_api::RepoMemoCore;
use repomemo_domain::{Chunk, Symbol};

async fn read(name: &str, code: &str) -> (Vec<Symbol>, Vec<Chunk>) {
    let directory = std::env::temp_dir().join(format!("repomemo-symbols-{name}-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Code".to_owned()).await.unwrap().id;
    let file = core.import_upload(workspace, name.to_owned(), code.as_bytes().to_vec(), None);
    let id = file.await.unwrap().id;
    core.index_artifact(id.clone()).await.unwrap();
    let symbols = core.list_symbols(id.clone()).await.unwrap();
    let chunks = core.get_artifact(id).await.unwrap().chunks;
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
    (symbols, chunks)
}

/// Reads `code` and compares what it declares, one `Kind name` after the other, and where its passages are said to be.
async fn declares(name: &str, code: &str, expected: &str, heading: &str) {
    let (symbols, chunks) = read(name, code).await;
    let found: Vec<String> = symbols
        .iter()
        .map(|symbol| format!("{:?} {}", symbol.kind, symbol.name))
        .collect();
    assert_eq!(found.join(", "), expected, "{name}");
    let headings: Vec<_> = chunks
        .iter()
        .filter_map(|chunk| chunk.heading_path.as_deref())
        .collect();
    assert_eq!(headings, [heading], "{name}");
}

#[tokio::test]
async fn c_and_cpp() {
    let code = "#ifndef CRANE_H\n#define CRANE_H\n#define MAX_LOAD 90\n#define TONS(x) ((x) * 1000)\n\ntypedef struct {\n  int load;\n} Crane;\n\
                enum Quay { NORTH, SOUTH };\nint lift(Crane *crane, int load);\nchar *crane_name(void) {\n  Crane other(1);\n  return 0;\n}\n#endif\n";
    declares(
        "crane.h",
        code,
        "Constant MAX_LOAD, Function TONS, TypeAlias Crane, Enum Quay, Function lift, Function crane_name",
        "MAX_LOAD, TONS, Crane, Quay, …",
    )
    .await;
    let code = "namespace port {\nclass Crane {\n public:\n  explicit Crane(int load);\n  int lift(int load) const { return load; }\n  ~Crane();\n};\n\
                template <typename T>\nT most(T a, T b) { return a > b ? a : b; }\nint& Crane::load() { return load_; }\nusing Id = int;\n}\n";
    declares(
        "crane.cpp",
        code,
        "Class Crane, Method Crane, Method lift, Method ~Crane, Function most, Method Crane::load, TypeAlias Id",
        "port",
    )
    .await;
}
