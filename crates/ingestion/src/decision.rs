//! What a decision record says about itself (V0.11.297): its status, when it was decided and by whom, from its front matter
//! (`status:`, `date:`, `deciders:`) or from the lines an architecture decision record has (`Status: Accepted`, a `Status`
//! heading followed by a word).

use crate::front_matter::{front_matter_fields, front_matter_list};
use repomemo_domain::DecisionRecord;

/// The statuses a decision has.
pub const DECISION_STATUSES: [&str; 4] = ["proposed", "accepted", "superseded", "rejected"];

/// A status as written, as one of the four. The words other templates use are mapped; anything else is `proposed`.
pub fn decision_status(written: &str) -> &'static str {
    let word = written
        .trim()
        .trim_matches(|c: char| !c.is_alphanumeric())
        .split(|c: char| !c.is_alphabetic())
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match word.as_str() {
        "accepted" | "approved" | "adopted" | "decided" | "final" => "accepted",
        "superseded" | "deprecated" | "obsolete" | "replaced" => "superseded",
        "rejected" | "declined" | "withdrawn" => "rejected",
        _ => "proposed",
    }
}

/// `2026-03-01` from the start of a written date, when it is one.
fn day(written: &str) -> Option<String> {
    let start: String = written.trim().trim_matches(['"', '\'']).chars().take(10).collect();
    let bytes = start.as_bytes();
    (bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| {
            if at == 4 || at == 7 {
                *byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        }))
    .then_some(start)
}

/// The value after `name:` on a line of an ADR, with list marks and bold marks around the name ignored.
fn adr_line<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let line = line
        .trim()
        .trim_start_matches(['-', '*', '+', ' '])
        .trim_start_matches("**");
    let (head, value) = line.split_once(':')?;
    head.trim_end_matches("**")
        .trim()
        .eq_ignore_ascii_case(name)
        .then(|| value.trim().trim_start_matches("**").trim())
}

/// The record a decision file holds. A file that says nothing is `proposed`, with no date and no deciders.
pub fn read_decision(text: &str) -> DecisionRecord {
    let fields = front_matter_fields(text);
    let field = |name: &str| {
        fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    let mut record = DecisionRecord {
        status: "proposed".to_owned(),
        decided_on: field("date").or_else(|| field("decided")).and_then(day),
        deciders: field("deciders").map(front_matter_list).unwrap_or_default(),
        origin: "front_matter".to_owned(),
    };
    if let Some(status) = field("status") {
        record.status = decision_status(status).to_owned();
        return record;
    }
    // An ADR: a `Status:` line, or a `Status` heading and the first word under it.
    record.origin = "adr".to_owned();
    let lines: Vec<&str> = text.lines().take(120).collect();
    for (at, line) in lines.iter().enumerate() {
        if let Some(value) = adr_line(line, "status") {
            record.status = decision_status(value).to_owned();
        } else if line.trim_start_matches('#').trim().eq_ignore_ascii_case("status") && line.starts_with('#') {
            if let Some(next) = lines[at + 1..].iter().find(|next| !next.trim().is_empty()) {
                record.status = decision_status(next).to_owned();
            }
        } else if record.decided_on.is_none() {
            record.decided_on = adr_line(line, "date").and_then(day);
        }
        if record.deciders.is_empty() {
            if let Some(value) = adr_line(line, "deciders") {
                record.deciders = front_matter_list(value);
            }
        }
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_the_adr_line_and_the_heading_give_the_same_record() {
        let front = read_decision("---\nstatus: Accepted\ndate: 2026-03-01\ndeciders: Ana, Bo\n---\n# Use Postgres");
        let line =
            read_decision("# 7. Use Postgres\n\nDate: 2026-03-01\nDeciders: Ana, Bo\nStatus: accepted\n\n## Context");
        let heading = read_decision(
            "# Use Postgres\n\n- Date: 2026-03-01\n- Deciders: Ana, Bo\n\n## Status\n\nAccepted by the team\n",
        );
        for record in [&front, &line, &heading] {
            assert_eq!(record.status, "accepted");
            assert_eq!(record.decided_on.as_deref(), Some("2026-03-01"));
            assert_eq!(record.deciders, vec!["Ana", "Bo"]);
        }
        assert_eq!(front.origin, "front_matter");
        assert_eq!(line.origin, "adr");
    }

    #[test]
    fn other_words_map_to_the_four_statuses_and_silence_is_proposed() {
        assert_eq!(decision_status("Approved"), "accepted");
        assert_eq!(decision_status("Deprecated by 0009"), "superseded");
        assert_eq!(decision_status("rejected."), "rejected");
        assert_eq!(decision_status("draft"), "proposed");
        assert_eq!(read_decision("# Just a title").status, "proposed");
        assert_eq!(read_decision("# Just a title").decided_on, None);
    }
}
