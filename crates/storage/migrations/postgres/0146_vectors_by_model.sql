-- The PostgreSQL form of migration 0146.
ALTER TABLE chunk_embeddings DROP CONSTRAINT chunk_embeddings_pkey;
ALTER TABLE chunk_embeddings ADD PRIMARY KEY (chunk_id, model);
