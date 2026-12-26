#![allow(dead_code)] // Each helper is used by the first module that needs it; until then only its tests call it.

//! What differs between SQLite and PostgreSQL in the text of a query (ADR 0011).
//!
//! Queries are written once, in SQLite's numbered form (`?1`), and `sql` turns them into PostgreSQL's (`$1`) when the backend asks
//! for it. The other helpers write the few constructs the two spell differently: JSON, case-insensitive comparison and
//! "insert unless it is there". Nothing here touches a connection, so it is tested without a database.

use std::borrow::Cow;

/// The databases the engine can run on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Backend {
    Sqlite,
    Postgres,
}

/// Rewrites the numbered placeholders of `query` for `backend`: `?1` stays on SQLite and becomes `$1` on PostgreSQL. A `?` inside
/// a quoted string or a quoted identifier is left alone, and so is a `?` that no digit follows.
pub(crate) fn sql(backend: Backend, query: &str) -> Cow<'_, str> {
    if backend == Backend::Sqlite || !query.contains('?') {
        return Cow::Borrowed(query);
    }
    let mut out = String::with_capacity(query.len());
    let mut quote: Option<char> = None;
    let mut chars = query.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                out.push(c);
                if c == q {
                    // A doubled quote stays inside the literal.
                    if chars.peek() == Some(&q) {
                        out.push(chars.next().unwrap_or(q));
                    } else {
                        quote = None;
                    }
                }
            }
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                out.push(c);
            }
            None if c == '?' && chars.peek().is_some_and(char::is_ascii_digit) => out.push('$'),
            None => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// The text at a JSON path (`$.a.b`) of a text column, as text. SQLite: `json_extract(col,'$.a.b')`; PostgreSQL:
/// `(col::jsonb #>> '{a,b}')`.
pub(crate) fn json_text(backend: Backend, column: &str, path: &str) -> String {
    match backend {
        Backend::Sqlite => format!("json_extract({column},'{path}')"),
        Backend::Postgres => {
            let keys = path
                .trim_start_matches('$')
                .trim_start_matches('.')
                .split('.')
                .collect::<Vec<_>>()
                .join(",");
            format!("({column}::jsonb #>> '{{{keys}}}')")
        }
    }
}

/// The time before which every change is there to be read, as the triggers of `workspace_changes` write it. SQLite has one writer
/// at a time, so that is now; PostgreSQL has several, and one that began before now may still add a change of a moment ago.
/// Ask for it in a statement of its own, before the one that reads.
pub(crate) fn settled_until(backend: Backend) -> &'static str {
    match backend {
        Backend::Sqlite => "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        Backend::Postgres => {
            "SELECT to_char(LEAST(clock_timestamp(), MIN(xact_start)) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"') \
             FROM pg_stat_activity WHERE datname = current_database() AND backend_xid IS NOT NULL"
        }
    }
}

/// The items of a JSON array at `path`, one row each, in a column named `value` on both databases. SQLite:
/// `json_each(col,'$.p')`; PostgreSQL: `jsonb_array_elements_text(col::jsonb -> 'p') AS json_each(value)`, so `json_each.value` reads
/// the same on both.
pub(crate) fn json_items(backend: Backend, column: &str, path: &str) -> String {
    match backend {
        Backend::Sqlite => format!("json_each({column},'{path}')"),
        Backend::Postgres => {
            let keys = path
                .trim_start_matches('$')
                .trim_start_matches('.')
                .split('.')
                .filter(|key| !key.is_empty())
                .collect::<Vec<_>>();
            let target = keys
                .iter()
                .fold(format!("{column}::jsonb"), |inner, key| format!("({inner} -> '{key}')"));
            format!("jsonb_array_elements_text({target}) AS json_each(value)")
        }
    }
}

/// The JSON object in a text column with one of its keys set to the JSON text `value`, as text. SQLite:
/// `json_set(col,'$.key',json(value))`; PostgreSQL: `jsonb_set(col::jsonb,'{key}',(value)::jsonb)::text`.
pub(crate) fn json_put(backend: Backend, column: &str, key: &str, value: &str) -> String {
    match backend {
        Backend::Sqlite => format!("json_set({column},'$.{key}',json({value}))"),
        Backend::Postgres => format!("jsonb_set({column}::jsonb,'{{{key}}}',({value})::jsonb)::text"),
    }
}

/// The JSON object in a text column without one of its keys, as text. SQLite: `json_remove(col,'$.key')`; PostgreSQL:
/// `(col::jsonb - 'key')::text`.
pub(crate) fn json_drop(backend: Backend, column: &str, key: &str) -> String {
    match backend {
        Backend::Sqlite => format!("json_remove({column},'$.{key}')"),
        Backend::Postgres => format!("({column}::jsonb - '{key}')::text"),
    }
}

/// A statement that builds JSON with `json_object` and `json_group_array`, which PostgreSQL calls `json_build_object` and
/// `json_agg` and gives back in a type of its own: cast what they build to `TEXT`.
pub(crate) fn json_build(backend: Backend, sql: &str) -> String {
    match backend {
        Backend::Sqlite => sql.to_owned(),
        Backend::Postgres => sql
            .replace("json_group_array(", "json_agg(")
            .replace("json_object(", "json_build_object("),
    }
}

/// `column` compared or ordered without regard to case. SQLite: `col COLLATE NOCASE`; PostgreSQL: `lower(col)`.
pub(crate) fn ci(backend: Backend, column: &str) -> String {
    match backend {
        Backend::Sqlite => format!("{column} COLLATE NOCASE"),
        Backend::Postgres => format!("lower({column})"),
    }
}

/// The seconds from one RFC 3339 time to another, with their fraction. SQLite: `julianday`; PostgreSQL: `EXTRACT(EPOCH …)`.
pub(crate) fn seconds_between(backend: Backend, from: &str, until: &str) -> String {
    match backend {
        Backend::Sqlite => format!("((julianday({until}) - julianday({from})) * 86400.0)"),
        Backend::Postgres => format!("EXTRACT(EPOCH FROM ({until}::timestamptz - {from}::timestamptz))"),
    }
}

/// Where `needle` first appears in `haystack`, counted from 1, or 0 when it does not. SQLite: `instr`; PostgreSQL: `strpos`.
pub(crate) fn position(backend: Backend, haystack: &str, needle: &str) -> String {
    match backend {
        Backend::Sqlite => format!("instr({haystack},{needle})"),
        Backend::Postgres => format!("strpos({haystack},{needle})"),
    }
}

/// A keyword query written for SQLite's FTS5 (quoted words, `*` for a prefix, joined by a space, `AND` or `OR`) as PostgreSQL's
/// `to_tsquery` reads it. Brackets around phrases are kept. `weights` names the parts of the text to look in (`"AD"`), or none for all of them.
pub(crate) fn word_query(query: &str, weights: &str) -> String {
    let parts: Vec<&str> = query.split('"').collect();
    let mut out = String::new();
    let mut joiner = "";
    let mut opened = String::new();
    for at in (1..parts.len()).step_by(2) {
        let after = parts.get(at + 1).copied().unwrap_or_default();
        opened.extend(parts[at - 1].matches('('));
        let words: Vec<&str> = parts[at]
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        if let Some(last) = words.len().checked_sub(1) {
            let phrase = words
                .iter()
                .enumerate()
                .map(
                    |(place, word)| match (place == last && after.starts_with('*'), weights) {
                        (false, "") => format!("'{word}'"),
                        (true, _) => format!("'{word}':*{weights}"),
                        (false, _) => format!("'{word}':{weights}"),
                    },
                )
                .collect::<Vec<_>>()
                .join(" <-> ");
            if !out.is_empty() {
                out.push_str(joiner);
            }
            out.push_str(&format!("{opened}({phrase})"));
            opened.clear();
        }
        out.extend(after.matches(')'));
        joiner = match after {
            _ if after.contains("OR") => " | ",
            _ if after.contains("NOT") => " & !",
            _ => " & ",
        };
    }
    out
}

/// A whole number that identifies a row of a table whose key is the hex text `key_column` (a SHA-256), for a list that hands out
/// ids to end one row. SQLite: its `rowid`; PostgreSQL has none, so it is the first 60 bits of the key, which are stable and do
/// not repeat in practice.
pub(crate) fn row_number(backend: Backend, key_column: &str) -> String {
    match backend {
        Backend::Sqlite => "rowid".to_owned(),
        Backend::Postgres => format!("(('x' || substr({key_column}, 1, 15))::bit(60)::bigint)"),
    }
}

/// What breaks a tie between rows with the same sort key, newest last: SQLite's `rowid` (insertion order); PostgreSQL has none, so
/// the table's text id, which is unique but not in insertion order. Use it after a time in `ORDER BY`.
pub(crate) fn tiebreak(backend: Backend, id_column: &str) -> String {
    match backend {
        Backend::Sqlite => "rowid".to_owned(),
        Backend::Postgres => id_column.to_owned(),
    }
}

/// The start of "insert, or do nothing when the row is there": `INSERT OR IGNORE INTO` on SQLite, `INSERT INTO` on PostgreSQL. Pair
/// it with `on_conflict_ignore` at the end of the statement.
pub(crate) fn insert_ignore(backend: Backend) -> &'static str {
    match backend {
        Backend::Sqlite => "INSERT OR IGNORE INTO",
        Backend::Postgres => "INSERT INTO",
    }
}

/// The end of an `insert_ignore` statement: nothing on SQLite, `ON CONFLICT DO NOTHING` on PostgreSQL.
pub(crate) fn on_conflict_ignore(backend: Backend) -> &'static str {
    match backend {
        Backend::Sqlite => "",
        Backend::Postgres => " ON CONFLICT DO NOTHING",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_change_only_on_postgres() {
        let query = "SELECT a FROM t WHERE x = ?1 AND y = ?2 AND z = ?1";
        assert_eq!(sql(Backend::Sqlite, query), query);
        assert_eq!(
            sql(Backend::Postgres, query),
            "SELECT a FROM t WHERE x = $1 AND y = $2 AND z = $1"
        );
    }

    #[test]
    fn a_question_mark_in_a_literal_or_without_a_digit_is_left_alone() {
        assert_eq!(
            sql(Backend::Postgres, "SELECT '?1', \"?2\", 'it''s ?3', ?4"),
            "SELECT '?1', \"?2\", 'it''s ?3', $4"
        );
        assert_eq!(sql(Backend::Postgres, "SELECT a ? b"), "SELECT a ? b");
    }

    #[test]
    fn position_and_row_number_follow_the_backend() {
        assert_eq!(position(Backend::Sqlite, "a", "?1"), "instr(a,?1)");
        assert_eq!(position(Backend::Postgres, "a", "?1"), "strpos(a,?1)");
        assert_eq!(row_number(Backend::Sqlite, "token_hash"), "rowid");
        assert_eq!(
            row_number(Backend::Postgres, "token_hash"),
            "(('x' || substr(token_hash, 1, 15))::bit(60)::bigint)"
        );
    }

    #[test]
    fn a_keyword_query_reads_the_same_on_postgres() {
        assert_eq!(
            word_query("\"multi tenant\"* AND \"api\"*", ""),
            "('multi' <-> 'tenant':*) & ('api':*)"
        );
        assert_eq!(
            word_query("\"envois\"* OR \"it's\"", ""),
            "('envois':*) | ('it' <-> 's')"
        );
        assert_eq!(word_query("\"guide.md\"", "AD"), "('guide':AD <-> 'md':AD)");
        assert_eq!(word_query("\"--\" \"one\"*", ""), "('one':*)");
        assert_eq!(word_query("\"--\"", ""), "");
        assert_eq!(
            word_query("(\"a\"* OR (\"b\" AND \"c\")) AND \"d\"", ""),
            "(('a':*) | (('b') & ('c'))) & ('d')"
        );
        assert_eq!(word_query("(\"a\"*) NOT (\"b\")", ""), "(('a':*)) & !(('b'))");
    }

    #[test]
    fn json_text_reads_a_path_on_both() {
        assert_eq!(
            json_text(Backend::Sqlite, "metadata_json", "$.a.b"),
            "json_extract(metadata_json,'$.a.b')"
        );
        assert_eq!(
            json_text(Backend::Postgres, "metadata_json", "$.a.b"),
            "(metadata_json::jsonb #>> '{a,b}')"
        );
    }

    #[test]
    fn json_items_name_their_column_value_on_both() {
        assert_eq!(
            json_items(Backend::Sqlite, "settings_json", "$.p"),
            "json_each(settings_json,'$.p')"
        );
        assert_eq!(
            json_items(Backend::Postgres, "settings_json", "$.p"),
            "jsonb_array_elements_text((settings_json::jsonb -> 'p')) AS json_each(value)"
        );
    }

    #[test]
    fn json_put_and_drop_change_one_key_on_both() {
        assert_eq!(json_put(Backend::Sqlite, "m", "k", "?1"), "json_set(m,'$.k',json(?1))");
        assert_eq!(
            json_put(Backend::Postgres, "m", "k", "?1"),
            "jsonb_set(m::jsonb,'{k}',(?1)::jsonb)::text"
        );
        assert_eq!(json_drop(Backend::Sqlite, "m", "k"), "json_remove(m,'$.k')");
        assert_eq!(json_drop(Backend::Postgres, "m", "k"), "(m::jsonb - 'k')::text");
    }

    #[test]
    fn case_insensitive_and_ignoring_inserts() {
        assert_eq!(ci(Backend::Sqlite, "name"), "name COLLATE NOCASE");
        assert_eq!(ci(Backend::Postgres, "name"), "lower(name)");
        assert_eq!(insert_ignore(Backend::Sqlite), "INSERT OR IGNORE INTO");
        assert_eq!(insert_ignore(Backend::Postgres), "INSERT INTO");
        assert_eq!(on_conflict_ignore(Backend::Postgres), " ON CONFLICT DO NOTHING");
    }
}
