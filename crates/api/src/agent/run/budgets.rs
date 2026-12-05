//! What keeps a run inside the model's window.

use super::*;

/// The earlier turns as the model's own conversation.
pub(crate) fn history_messages(history: &[AgentHistoryTurn]) -> Vec<ChatMessage> {
    history
        .iter()
        .flat_map(|turn| {
            [
                ChatMessage::new(ChatRole::User, turn.question.clone()),
                ChatMessage::new(ChatRole::Assistant, turn.answer.clone()),
            ]
        })
        .collect()
}

pub(crate) fn estimate_tokens(messages: &[ChatMessage]) -> usize {
    messages
        .iter()
        .map(|message| {
            message.content.chars().count()
                + message
                    .tool_calls
                    .iter()
                    .map(|call| call.arguments.to_string().chars().count() + call.name.len())
                    .sum::<usize>()
        })
        .sum::<usize>()
        / 4
}

pub(crate) const OMITTED: &str = "[an earlier result was left out to keep within the model's window]";

/// Keeps the conversation within half of the model's window: the oldest tool results are replaced by a note until it fits. The
/// system message, the person's messages and the newest results stay.
pub(crate) fn fit_to_budget(messages: &mut [ChatMessage], context_tokens: u32) {
    let budget = (context_tokens as usize / 2).max(256);
    for index in 0..messages.len() {
        if estimate_tokens(messages) <= budget {
            return;
        }
        // Never the newest tool message: the model is about to read it.
        let newest_tool = messages.iter().rposition(|message| message.role == ChatRole::Tool);
        if messages[index].role == ChatRole::Tool && Some(index) != newest_tool && messages[index].content != OMITTED {
            messages[index].content = OMITTED.to_owned();
        }
    }
}
