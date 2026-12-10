-- Memory cards in keyword search (V0.11.287): each card's title, body and the titles of the files it cites, kept by
-- triggers on the cards and on their citations.
CREATE VIRTUAL TABLE memory_cards_fts USING fts5(
  title,
  body,
  cited_titles,
  card_id UNINDEXED,
  workspace_id UNINDEXED,
  tokenize='unicode61 remove_diacritics 2'
);

CREATE TRIGGER memory_cards_fts_ai AFTER INSERT ON memory_cards BEGIN
  INSERT INTO memory_cards_fts(title, body, cited_titles, card_id, workspace_id)
  VALUES (new.title, new.body_markdown,
    COALESCE((SELECT group_concat(artifacts.title, ' ') FROM links
      LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
      JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END
      WHERE links.from_type = 'memory_card' AND links.from_id = new.id), ''),
    new.id, new.workspace_id);
END;

CREATE TRIGGER memory_cards_fts_au AFTER UPDATE OF title, body_markdown ON memory_cards BEGIN
  UPDATE memory_cards_fts SET title = new.title, body = new.body_markdown WHERE card_id = new.id;
END;

CREATE TRIGGER memory_cards_fts_ad AFTER DELETE ON memory_cards BEGIN
  DELETE FROM memory_cards_fts WHERE card_id = old.id;
END;

CREATE TRIGGER memory_cards_fts_cited AFTER INSERT ON links WHEN new.from_type = 'memory_card' BEGIN
  UPDATE memory_cards_fts SET cited_titles =
    COALESCE((SELECT group_concat(artifacts.title, ' ') FROM links
      LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
      JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END
      WHERE links.from_type = 'memory_card' AND links.from_id = new.from_id), '')
  WHERE card_id = new.from_id;
END;

CREATE TRIGGER memory_cards_fts_uncited AFTER DELETE ON links WHEN old.from_type = 'memory_card' BEGIN
  UPDATE memory_cards_fts SET cited_titles =
    COALESCE((SELECT group_concat(artifacts.title, ' ') FROM links
      LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
      JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END
      WHERE links.from_type = 'memory_card' AND links.from_id = old.from_id), '')
  WHERE card_id = old.from_id;
END;

INSERT INTO memory_cards_fts(title, body, cited_titles, card_id, workspace_id)
SELECT memory_cards.title, memory_cards.body_markdown,
    COALESCE((SELECT group_concat(artifacts.title, ' ') FROM links
      LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id
      JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END
      WHERE links.from_type = 'memory_card' AND links.from_id = memory_cards.id), ''),
    memory_cards.id, memory_cards.workspace_id
FROM memory_cards;
