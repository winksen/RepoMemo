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

#[tokio::test]
async fn ruby_kotlin_swift_and_scala() {
    let code = "module Port\n  LOAD = 90\n  class Crane\n    def lift(load)\n      load\n    end\n    def self.all; end\n  end\nend\ndef greet; end\n";
    declares(
        "crane.rb",
        code,
        "Class Port, Constant LOAD, Class Crane, Method lift, Method all, Function greet",
        "Port, greet",
    )
    .await;
    let code = "interface Lifts { fun lift(load: Int): Int }\nenum class Quay { NORTH }\ntypealias Id = Int\nval top = 1\n\
                data class Crane(val load: Int) : Lifts {\n  val name = \"x\"\n  override fun lift(load: Int): Int {\n    val local = 1\n    return load\n  }\n}\n\
                object Port\nfun greet() {}\n";
    declares(
        "Crane.kt",
        code,
        "Interface Lifts, Method lift, Enum Quay, TypeAlias Id, Property top, Class Crane, Property name, Method lift, Class Port, Function greet",
        "Lifts, Quay, Id, top, …",
    )
    .await;
    let code = "protocol Lifts { func lift(_ load: Int) -> Int }\nenum Quay { case north }\ntypealias Id = Int\n\
                struct Crane: Lifts {\n  let load = 90\n  func lift(_ load: Int) -> Int { let local = 1; return load }\n}\n\
                extension Crane { func paint() {} }\nfunc greet() {}\n";
    declares(
        "Crane.swift",
        code,
        "Interface Lifts, Method lift, Enum Quay, TypeAlias Id, Class Crane, Property load, Method lift, Method paint, Function greet",
        "Lifts, Quay, Id, Crane, …",
    )
    .await;
    let code = "trait Lifts {\n  def lift(load: Int): Int\n}\nclass Crane(val load: Int) extends Lifts {\n  val name = \"x\"\n\
                \x20 def lift(load: Int): Int = {\n    val local = 1\n    load\n  }\n}\nobject Port {\n  type Id = Int\n}\n";
    declares(
        "Crane.scala",
        code,
        "Interface Lifts, Method lift, Class Crane, Property name, Method lift, Class Port, TypeAlias Id",
        "Lifts, Crane, Port",
    )
    .await;
}

#[tokio::test]
async fn shell_and_powershell() {
    let code = "#!/bin/sh\nset -e\nlift() {\n  echo up\n}\nfunction lower {\n  echo down\n}\nlift\n";
    declares("crane.sh", code, "Function lift, Function lower", "lift, lower").await;
    let code = "function Get-Crane {\n  param([int]$Load)\n  $Load\n}\nclass Crane {\n  [int]$Load\n  [int] Lift([int]$load) { return $load }\n}\nenum Quay { North }\n";
    declares(
        "crane.ps1",
        code,
        "Function Get-Crane, Class Crane, Method Lift, Enum Quay",
        "Get-Crane, Crane, Quay",
    )
    .await;
}

#[tokio::test]
async fn sql_css_and_terraform() {
    let code = "-- cranes\nCREATE TABLE IF NOT EXISTS port.\"crane\" (\n  id INT\n);\ncreate or replace function lift(load int)\nreturns int as $$ select 1 $$;\n\
                CREATE UNIQUE INDEX idx_crane ON crane (id);\nSELECT 1;\n";
    declares(
        "crane.sql",
        code,
        "Class port.crane, Function lift, Config idx_crane",
        "port.crane, lift, idx_crane",
    )
    .await;
    let code = ":root {\n  --quay: 4px;\n  color: red;\n}\n.crane > a, #port { margin: 0 }\n@media print {\n  .crane { display: none }\n}\n@keyframes lift { from { top: 0 } }\n";
    declares(
        "crane.css",
        code,
        "Class :root, Variable --quay, Class .crane > a, #port, Class .crane, Config lift",
        ":root, .crane > a, #port, lift",
    )
    .await;
    let code = "terraform {\n  required_version = \">= 1\"\n}\nvariable \"region\" {}\nresource \"aws_s3_bucket\" \"logs\" {\n  bucket = \"x\"\n  rule {\n    id = 1\n  }\n}\n\
                data \"aws_ami\" \"base\" {}\nmodule \"net\" {\n  source = \"./net\"\n}\n";
    declares(
        "main.tf",
        code,
        "Config region, Config aws_s3_bucket.logs, Config data.aws_ami.base, Config module.net",
        "region, aws_s3_bucket.logs, data.aws_ami.base, module.net",
    )
    .await;
}

#[tokio::test]
async fn dart_lua_and_elixir() {
    let code = "typedef Id = int;\nmixin Lifts {}\nenum Quay { north }\nclass Crane with Lifts {\n  Crane(this.load);\n  final int load;\n\
                \x20 int lift(int load) {\n    return load;\n  }\n  int get most => 1;\n}\nvoid greet() {}\n";
    declares(
        "crane.dart",
        code,
        "TypeAlias Id, Interface Lifts, Enum Quay, Class Crane, Method Crane, Method lift, Method most, Function greet",
        "Id, Lifts, Quay, Crane, …",
    )
    .await;
    let code = "local M = {}\nfunction M.lift(load)\n  return load\nend\nlocal function greet() end\nM.lower = function(load) return 0 end\nfunction M:paint() end\nreturn M\n";
    declares(
        "crane.lua",
        code,
        "Function M.lift, Function greet, Function M.lower, Function M:paint",
        "M.lift, greet, M.lower, M:paint",
    )
    .await;
    let code = "defmodule Port.Crane do\n  def lift(load) when load > 0 do\n    load\n  end\n  defp secret, do: 1\n  IO.puts(\"x\")\nend\n\
                defprotocol Lifts do\n  def lift(crane)\nend\n";
    declares(
        "crane.ex",
        code,
        "Class Port.Crane, Function lift, Function secret, Interface Lifts, Function lift",
        "Port.Crane, Lifts",
    )
    .await;
}

#[tokio::test]
async fn components() {
    let code = "<template>\n  <button @click=\"lift\">Up</button>\n</template>\n\n<script setup lang=\"ts\">\n// up\nfunction lift(load: number) {\n  return load;\n}\n</script>\n\n\
                <style>\n.crane { top: 0 }\n</style>\n";
    declares("Crane.vue", code, "Function lift", "lift").await;
    let code = "<script>\n  class Crane {\n    lift() {}\n  }\n</script>\n\n<h1>Port</h1>\n";
    declares("Crane.svelte", code, "Class Crane, Method lift", "Crane").await;
    let code = "---\nfunction lift() {}\n---\n<h1>Port</h1>\n<script>\nfunction lower() {}\n</script>\n";
    declares("Crane.astro", code, "Function lift, Function lower", "lift, lower").await;
}

#[tokio::test]
async fn builds_and_pipelines() {
    let code = "ARG V=1\nFROM --platform=linux/amd64 rust:1 AS build\nRUN cargo build\nFROM debian:stable\nCOPY --from=build /a /a\n";
    declares(
        "Dockerfile",
        code,
        "Config build, Config debian:stable",
        "build, debian:stable",
    )
    .await;
    let code = "CC := gcc\n.PHONY: all\nall: crane\n\t$(CC) x.c\nport/crane.o: crane.c\n%.o: %.c\n";
    declares("Makefile", code, "Config all, Config port/crane.o", "all, port/crane.o").await;
    let code = "name: x\nservices:\n  # the database\n  db:\n    image: postgres\n    ports:\n      - \"1:1\"\n  web:\n    build: .\nvolumes:\n  data:\n";
    declares("docker-compose.yml", code, "Config db, Config web", "db, web").await;
}

#[tokio::test]
async fn protocols_and_schemas() {
    let code = "syntax = \"proto3\";\nmessage Crane {\n  int32 load = 1;\n}\nservice Port {\n  rpc Lift(Crane) returns (Crane);\n}\n";
    declares(
        "crane.proto",
        code,
        "Class Crane, Interface Port, Endpoint Lift",
        "Crane, Port, Lift",
    )
    .await;
    let code = "scalar Date\ntype Crane implements Node {\n  load: Int\n}\nextend type Query {\n  crane(id: ID!): Crane\n}\nenum Quay { NORTH }\n";
    declares(
        "crane.graphql",
        code,
        "TypeAlias Date, Class Crane, Class Query, Endpoint crane, Enum Quay",
        "Date, Crane, Query, crane, …",
    )
    .await;
    let code = "openapi: 3.0.0\npaths:\n  /cranes/{id}:\n    get:\n      operationId: getCrane\n      responses: {}\n    delete:\n      responses: {}\ncomponents: {}\n";
    declares(
        "port.yaml",
        code,
        "Endpoint GET /cranes/{id}, Function getCrane, Endpoint DELETE /cranes/{id}",
        "GET /cranes/{id}, getCrane, DELETE /cranes/{id}",
    )
    .await;
}

#[tokio::test]
async fn documentation_finds_a_symbol() {
    let (symbols, _) = read(
        "crane.rs",
        "/// Hoists a load above the quay.\n#[inline]\npub fn lift(load: u32) {}\n\n// apart\n\nfn lower() {}\n",
    )
    .await;
    let said = |at: usize| symbols[at].metadata["documentation"].as_str();
    assert_eq!([said(0), said(1)], [Some("Hoists a load above the quay."), None]);
    let (symbols, _) = read(
        "crane.py",
        "def lift(load):\n    \"\"\"Hoists a load.\n\n    Slowly.\n    \"\"\"\n    return load\n",
    )
    .await;
    assert_eq!(symbols[0].metadata["documentation"], "Hoists a load. Slowly.");
    let (symbols, _) = read("Crane.java", "/**\n * Hoists a load.\n */\nclass Crane {}\n").await;
    assert_eq!(symbols[0].metadata["documentation"], "Hoists a load.");

    let directory = std::env::temp_dir().join(format!("repomemo-said-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Code".to_owned()).await.unwrap().id;
    let code = "// Hoists a load above the quay.\nfunction lift() {}\nfunction hoists() {}\n";
    let file = core.import_upload(workspace.clone(), "crane.ts".to_owned(), code.into(), None);
    core.index_artifact(file.await.unwrap().id).await.unwrap();
    for (query, expected) in [
        ("quay load", vec!["lift"]),
        ("hoists", vec!["hoists", "lift"]),
        ("quay crane", vec![]),
    ] {
        let found = core.search_symbols(workspace.clone(), query.to_owned()).await.unwrap();
        let names: Vec<_> = found.iter().map(|hit| hit.symbol.name.as_str()).collect();
        assert_eq!(names, expected, "{query}");
    }
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn a_symbol_names_the_files_that_use_it() {
    let directory = std::env::temp_dir().join(format!("repomemo-usages-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Code".to_owned()).await.unwrap().id;
    let files = [
        ("crane.ts", "export function lift(load: number) {\n  return load;\n}\n"),
        (
            "quay.ts",
            "import { lift } from './crane';\n\nlift(1);\nlift(2);\nlifted();\n",
        ),
        ("guide.md", "Call `lift` first.\n"),
        ("other.ts", "const shoplift = 1;\n"),
    ];
    for (name, text) in files {
        let file = core.import_upload(workspace.clone(), name.to_owned(), text.into(), None);
        core.index_artifact(file.await.unwrap().id).await.unwrap();
    }
    let found = core.symbol_usages(&workspace, "lift").await.unwrap();
    let files: Vec<_> = found.iter().map(|file| (file.title.as_str(), file.places)).collect();
    assert_eq!(files, [("quay.ts", 3), ("guide.md", 1)]);
    let lines: Vec<_> = found[0].lines.iter().map(|line| line.line).collect();
    assert_eq!(lines, [1, 3, 4]);
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn code_comes_before_its_tests_and_generated_code_last() {
    let directory = std::env::temp_dir().join(format!("repomemo-roles-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Code".to_owned()).await.unwrap().id;
    let login = "login(user);\n".repeat(6);
    let files = [
        (
            "api.ts",
            format!("// @generated by a tool\nfunction login() {{}}\n{login}"),
        ),
        ("login.test.ts", format!("test('login', () => {{\n{login}}});\n")),
        (
            "session.ts",
            "export function login(user: string) {\n  return open(user);\n}\n".to_owned(),
        ),
    ];
    for (name, text) in files {
        let file = core.import_upload(workspace.clone(), name.to_owned(), text.into_bytes(), None);
        core.index_artifact(file.await.unwrap().id).await.unwrap();
    }
    for (query, expected) in [("login", ["session.ts", "login.test.ts", "api.ts"])] {
        let request = repomemo_domain::SearchRequest {
            workspace_id: workspace.clone(),
            query: query.to_owned(),
            ..Default::default()
        };
        let found = core.search_workspace(request).await.unwrap();
        let mut titles: Vec<_> = found.iter().map(|hit| hit.title.as_str()).collect();
        titles.dedup();
        assert_eq!(titles, expected);
    }
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}

#[tokio::test]
async fn imports_link_files() {
    let directory = std::env::temp_dir().join(format!("repomemo-imports-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Code".to_owned()).await.unwrap().id;
    let cell = serde_json::json!({ "cell_type": "code", "source": "import numpy as np\nfrom port import crane", "outputs": [] });
    let notebook = serde_json::json!({ "cells": [cell], "metadata": {}, "nbformat": 4 }).to_string();
    let files = [
        (
            "quay.ts",
            "import { lift } from \"./crane\";\nimport x from \"react\";\n",
        ),
        ("crane.ts", "export function lift() {}\n"),
        ("port.py", "import os\nfrom .winch import pull\n"),
        ("winch.py", "def pull(): pass\n"),
        ("lib.rs", "pub mod hoist;\nmod inline { }\n"),
        ("hoist.rs", "fn up() {}\n"),
        ("main.cpp", "#include <vector>\n#include \"crane.h\"\n"),
        ("crane.h", "int lift();\n"),
        ("run.sh", "source ./env.sh\n"),
        ("env.sh", "A=1\n"),
        ("study.ipynb", notebook.as_str()),
    ];
    let mut ids = std::collections::HashMap::new();
    for (name, text) in files {
        let file = core.import_upload(workspace.clone(), name.to_owned(), text.into(), None);
        let id = file.await.unwrap().id;
        core.index_artifact(id.clone()).await.unwrap();
        ids.insert(name, id);
    }
    let pairs = [
        ("quay.ts", "crane.ts"),
        ("port.py", "winch.py"),
        ("lib.rs", "hoist.rs"),
        ("main.cpp", "crane.h"),
        ("run.sh", "env.sh"),
        ("study.ipynb", "port.py"),
    ];
    for (from, to) in pairs {
        let used = core.artifact_mentions(&ids[from]).await.unwrap().mentions;
        assert_eq!(
            used.iter().map(|file| file.title.as_str()).collect::<Vec<_>>(),
            [to],
            "{from}"
        );
        let by = core.artifact_mentions(&ids[to]).await.unwrap().mentioned_in;
        assert_eq!(
            by.iter().map(|file| file.title.as_str()).collect::<Vec<_>>(),
            [from],
            "{to}"
        );
    }
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
