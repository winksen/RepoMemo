//! The languages whose declarations are read since V0.14.59, by the names their grammars give to the parts of a file.

use repomemo_domain::SymbolKind;
use tree_sitter::{Language, Node};

use crate::{first_child_of_kind, has_ancestor_kind};

pub(crate) fn grammar(language: &str) -> Option<Language> {
    Some(match language {
        // The grammar of C++ reads C too, and a `.h` may be either.
        "C" | "C++" => tree_sitter_cpp::LANGUAGE.into(),
        "Ruby" => tree_sitter_ruby::LANGUAGE.into(),
        "Kotlin" => tree_sitter_kotlin_ng::LANGUAGE.into(),
        "Swift" => tree_sitter_swift::LANGUAGE.into(),
        "Scala" => tree_sitter_scala::LANGUAGE.into(),
        "Shell" => tree_sitter_bash::LANGUAGE.into(),
        "PowerShell" => tree_sitter_powershell::LANGUAGE.into(),
        "CSS" => tree_sitter_css::LANGUAGE.into(),
        "Terraform" => tree_sitter_hcl::LANGUAGE.into(),
        "Dart" => tree_sitter_dart::LANGUAGE.into(),
        "Lua" => tree_sitter_lua::LANGUAGE.into(),
        "Elixir" => tree_sitter_elixir::LANGUAGE.into(),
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
    let child = |kind: &str| first_child_of_kind(node, kind).and_then(read);
    let inside = |kinds: &[&str]| kinds.iter().any(|kind| has_ancestor_kind(node, kind));
    let member = |kinds: &[&str]| {
        if inside(kinds) {
            SymbolKind::Method
        } else {
            SymbolKind::Function
        }
    };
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
        ("Ruby", "class" | "module") => (SymbolKind::Class, field("name")?),
        ("Ruby", "method") => (member(&["class", "module", "singleton_class"]), field("name")?),
        ("Ruby", "singleton_method") => (SymbolKind::Method, field("name")?),
        ("Ruby", "assignment") => {
            let name = node
                .child_by_field_name("left")
                .filter(|name| name.kind() == "constant")?;
            (SymbolKind::Constant, read(name)?)
        }
        ("Kotlin", "class_declaration") => {
            let kind = if first_child_of_kind(node, "enum_class_body").is_some() {
                SymbolKind::Enum
            } else if first_child_of_kind(node, "interface").is_some() {
                SymbolKind::Interface
            } else {
                SymbolKind::Class
            };
            (kind, field("name")?)
        }
        ("Kotlin", "object_declaration") => (SymbolKind::Class, field("name")?),
        ("Kotlin", "function_declaration") => (member(&["class_body", "enum_class_body"]), field("name")?),
        ("Kotlin", "type_alias") => (SymbolKind::TypeAlias, field("type")?),
        ("Kotlin", "property_declaration") if !inside(&["function_body"]) => {
            let name = first_child_of_kind(node, "variable_declaration")?;
            (SymbolKind::Property, read(first_child_of_kind(name, "identifier")?)?)
        }
        ("Swift", "class_declaration") => match field("declaration_kind")?.as_str() {
            // The type is declared elsewhere.
            "extension" => return None,
            "enum" => (SymbolKind::Enum, field("name")?),
            _ => (SymbolKind::Class, field("name")?),
        },
        ("Swift", "protocol_declaration") => (SymbolKind::Interface, field("name")?),
        ("Swift", "protocol_function_declaration") => (SymbolKind::Method, field("name")?),
        ("Swift", "function_declaration") => (member(&["class_body", "enum_class_body"]), field("name")?),
        ("Swift", "typealias_declaration") => (SymbolKind::TypeAlias, field("name")?),
        ("Swift", "property_declaration") if !inside(&["function_body"]) => (SymbolKind::Property, field("name")?),
        ("Scala", "class_definition" | "object_definition") => (SymbolKind::Class, field("name")?),
        ("Scala", "trait_definition") => (SymbolKind::Interface, field("name")?),
        ("Scala", "enum_definition") => (SymbolKind::Enum, field("name")?),
        ("Scala", "type_definition") => (SymbolKind::TypeAlias, field("name")?),
        ("Scala", "function_definition" | "function_declaration") => {
            (member(&["template_body", "enum_body"]), field("name")?)
        }
        ("Scala", "val_definition") if !inside(&["block", "indented_block", "function_definition"]) => {
            (SymbolKind::Property, field("pattern")?)
        }
        ("Shell", "function_definition") => (SymbolKind::Function, field("name")?),
        ("PowerShell", "function_statement") => (SymbolKind::Function, child("function_name")?),
        ("PowerShell", "class_statement") => (SymbolKind::Class, child("simple_name")?),
        ("PowerShell", "enum_statement") => (SymbolKind::Enum, child("simple_name")?),
        ("PowerShell", "class_method_definition") => (SymbolKind::Method, child("simple_name")?),
        ("CSS", "rule_set") => (SymbolKind::Class, child("selectors")?),
        ("CSS", "keyframes_statement") => (SymbolKind::Config, child("keyframes_name")?),
        ("CSS", "declaration") => {
            let name = child("property_name").filter(|name| name.starts_with("--"))?;
            (SymbolKind::Variable, name)
        }
        // `resource "aws_s3_bucket" "logs"` is `aws_s3_bucket.logs`, as the rest of the code calls it.
        ("Terraform", "block") if !inside(&["block"]) => {
            let mut cursor = node.walk();
            let labels = node
                .named_children(&mut cursor)
                .filter(|child| child.kind() == "string_lit");
            let labels: Vec<String> = labels.filter_map(read).map(|label| label.replace('"', "")).collect();
            let name = match (child("identifier")?.as_str(), labels.join(".")) {
                (_, labels) if labels.is_empty() => return None,
                ("resource" | "variable" | "output", labels) => labels,
                (kind, labels) => format!("{kind}.{labels}"),
            };
            (SymbolKind::Config, name)
        }
        ("Dart", "class_declaration") => (SymbolKind::Class, field("name")?),
        ("Dart", "mixin_declaration") => (SymbolKind::Interface, field("name")?),
        ("Dart", "extension_declaration") => (SymbolKind::Class, field("name")?),
        ("Dart", "enum_declaration") => (SymbolKind::Enum, field("name")?),
        ("Dart", "type_alias") => (SymbolKind::TypeAlias, child("type_identifier")?),
        ("Dart", "function_signature" | "getter_signature" | "setter_signature") if !inside(&["function_body"]) => {
            (member(&["class_body", "extension_body", "enum_body"]), field("name")?)
        }
        ("Dart", "constructor_signature" | "factory_constructor_signature") => (SymbolKind::Method, field("name")?),
        ("Lua", "function_declaration") => (SymbolKind::Function, field("name")?),
        ("Lua", "assignment_statement") => {
            first_child_of_kind(first_child_of_kind(node, "expression_list")?, "function_definition")?;
            (SymbolKind::Function, child("variable_list")?)
        }
        ("Elixir", "call") => {
            let named = first_child_of_kind(node, "arguments")?.named_child(0)?;
            let kind = match field("target")?.as_str() {
                "defmodule" => SymbolKind::Class,
                "defprotocol" => SymbolKind::Interface,
                "def" | "defp" | "defmacro" | "defmacrop" | "defguard" | "defguardp" | "defdelegate" => {
                    SymbolKind::Function
                }
                _ => return None,
            };
            // `def lift(load) when load > 0`
            let named = named.child_by_field_name("left").unwrap_or(named);
            (kind, read(named.child_by_field_name("target").unwrap_or(named))?)
        }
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
