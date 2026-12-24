//! How long the texts people write may be (V0.12.134), in characters. The server and the storage crate check these, and the web
//! client's fields stop at them: `apps/desktop/src/lib/limits.ts` holds the same list, and a test compares the two. A limit only
//! one place knows stays beside its code.

macro_rules! limits {
    ($($(#[$doc:meta])* $name:ident = $value:literal;)*) => {
        $($(#[$doc])* pub const $name: usize = $value;)*
        #[cfg(test)]
        const ALL: &[(&str, usize)] = &[$((stringify!($name), $name)),*];
    };
}

limits! {
    /// People, organizations, workspaces, projects, milestones, chats and files.
    NAME_CHARS = 120;
    /// Folders, tokens, destinations, saved views, routines and glossary terms.
    SHORT_NAME_CHARS = 80;
    /// Task labels and states.
    LABEL_CHARS = 40;
    TASK_TITLE_CHARS = 180;
    /// Task descriptions, project goals and comments.
    BODY_CHARS = 5_000;
    /// Organization descriptions, and notes on references and search feedback.
    NOTE_CHARS = 500;
    GLOSSARY_DEFINITION_CHARS = 1_000;
    /// One line CAIRN remembers about a person.
    PERSONAL_MEMORY_CHARS = 280;
    ROUTINE_PROMPT_CHARS = 2_000;
    BRIEF_SECTION_CHARS = 900;
    /// The language a person asks answers in.
    LANGUAGE_CHARS = 40;
    GREETING_CHARS = 120;
    ORGANIZATION_INSTRUCTIONS_CHARS = 4_000;
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_web_client_has_the_same_limits() {
        let client = include_str!("../../../apps/desktop/src/lib/limits.ts");
        for (name, value) in super::ALL {
            assert!(
                client.contains(&format!("export const {name} = {value};")),
                "{name} = {value}"
            );
        }
        assert_eq!(client.matches("export const ").count(), super::ALL.len());
    }
}
