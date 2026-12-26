-- The words of the keyword index, to find the one a misspelt word was meant to be (V0.14.90). It holds nothing of its own.
CREATE VIRTUAL TABLE chunks_fts_words USING fts5vocab('chunks_fts', 'row');
