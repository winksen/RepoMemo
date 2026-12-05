-- Unanswered questions without their words (V0.11.40): the findings written before kept the question a person typed, in the
-- title, the evidence and the fingerprint. They are removed; the next weekly pass writes them again as a count and shared words.
DELETE FROM agent_upkeep_findings WHERE kind = 'unanswered_question';
