//! The languages whose declarations are read since V0.14.59, by the names their grammars give to the parts of a file.

use repomemo_domain::SymbolKind;
use tree_sitter::{Language, Node};

use crate::has_ancestor_kind;

pub(crate) fn grammar(language: &str) -> Option<Language> {
    Some(match language {
        // The grammar of C++ reads C too, and a `.h` may be either.
        "C" | "C++" => tree_sitter_cpp::LANGUAGE.into(),
        _ => return None,
    })
}

/// What a node declares, and its name.
pub(crate) fn declaration(node: Node<'_>, language: &str, text: &str) -> Option<(SymbolKind, String)> {
    let read = |node: Node<'_>| {
        let words = node.utf8_text(text.as_bytes()).ok()?.split_whitespace();
        let name = words.collect::<Vec<_>>().join(" ");
        (!name.is_empty() && name.len() <= 160).then_some(name)
    };
    let field = |name: &str| node.child_by_field_name(name).and_then(read);
    let inside = |kinds: &[&str]| kinds.iter().any(|kind| has_ancestor_kind(node, kind));
    let found = match (language, node.kind()) {
        ("C" | "C++", "function_definition" | "declaration" | "field_declaration") => {
            let (name, is_function) = declared(node)?;
            // Inside a function, `Crane goliath(90);` looks the same as a declaration.
            if !is_function || inside(&["compound_statement"]) {
                return None;
            }
            let name = read(name)?;
            let is_method = name.contains("::") || inside(&["field_declaration_list"]);
            (
                if is_method {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                },
                name,
            )
        }
        ("C" | "C++", "class_specifier" | "struct_specifier" | "union_specifier") => {
            node.child_by_field_name("body")?;
            (SymbolKind::Class, field("name")?)
        }
        ("C" | "C++", "enum_specifier") => {
            node.child_by_field_name("body")?;
            (SymbolKind::Enum, field("name")?)
        }
        ("C" | "C++", "type_definition") => (SymbolKind::TypeAlias, read(declared(node)?.0)?),
        ("C" | "C++", "alias_declaration") => (SymbolKind::TypeAlias, field("name")?),
        // One without a value says only that the file was read.
        ("C" | "C++", "preproc_def") => {
            node.child_by_field_name("value")?;
            (SymbolKind::Constant, field("name")?)
        }
        ("C" | "C++", "preproc_function_def") => (SymbolKind::Function, field("name")?),
        _ => return None,
    };
    Some(found)
}

/// The name inside the declarators of C (`*(*name)(int)`), and whether it is that of a function.
fn declared(node: Node<'_>) -> Option<(Node<'_>, bool)> {
    let (mut at, mut is_function) = (node, false);
    loop {
        let next = at.child_by_field_name("declarator");
        // The declarator of a reference has no name in the grammar.
        let next = next.or_else(|| at.kind().ends_with("reference_declarator").then(|| at.named_child(0))?);
        let Some(next) = next else { break };
        at = next;
        is_function |= at.kind() == "function_declarator";
    }
    (at != node).then_some((at, is_function))
}
