-- What a model costs (V0.13.77), in millionths of a US dollar for a million tokens: read, written, and read again from the provider's cache.
-- None is unknown.
ALTER TABLE cairn_models ADD COLUMN price_input BIGINT;
ALTER TABLE cairn_models ADD COLUMN price_output BIGINT;
ALTER TABLE cairn_models ADD COLUMN price_cached BIGINT;
