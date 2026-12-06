-- Background AI under CAIRN (V0.11.82): providers report no tokens for search vectors or image descriptions, so an estimate is
-- kept beside the day's calls. It counts in the organization's monthly CAIRN token budget.
ALTER TABLE ai_usage_daily ADD COLUMN tokens INTEGER NOT NULL DEFAULT 0;
